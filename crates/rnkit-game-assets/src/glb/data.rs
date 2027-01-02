use super::{Document, invalid};
use gltf::{accessor::DataType, buffer::View};
use image::{ImageFormat, ImageReader, Limits};
use std::io::{self, Cursor};

fn bytes<'a>(view: &View<'_>, blob: &'a [u8]) -> &'a [u8] {
    &blob[view.offset()..][..view.length()]
}

fn fits(view: &View<'_>, offset: usize, count: usize, element: usize, align: usize) -> bool {
    let stride = view.stride().unwrap_or(element);
    count > 0
        && stride >= element
        && stride <= 252
        && stride.is_multiple_of(align)
        && offset.is_multiple_of(align)
        && view.offset().is_multiple_of(align)
        && offset
            .checked_add(element)
            .and_then(|n| view.length().checked_sub(n))
            .is_some_and(|free| count - 1 <= free / stride)
}

pub(super) fn buffers(doc: &Document, blob: &[u8]) -> io::Result<()> {
    let length = doc
        .buffers()
        .next()
        .ok_or_else(|| invalid("missing buffer"))?
        .length();
    if length > blob.len() || blob.len() - length > 3 {
        return Err(invalid(
            "embedded buffer length does not match the BIN chunk",
        ));
    }
    for view in doc.views() {
        if view.length() == 0
            || view
                .offset()
                .checked_add(view.length())
                .is_none_or(|n| n > length)
        {
            return Err(invalid(format!(
                "buffer view {} is outside the embedded buffer",
                view.index()
            )));
        }
    }
    let mut budget = 192usize << 20;
    for a in doc.accessors() {
        let err = || {
            invalid(format!(
                "accessor {} has invalid count, offset, stride or sparse data",
                a.index()
            ))
        };
        let (n, size, align) = (a.count(), a.size(), a.data_type().size());
        budget = budget
            .checked_sub(n.checked_mul(size).ok_or_else(err)?)
            .ok_or_else(|| invalid("expanded accessor data exceeds 192 MiB"))?;
        if let Some(view) = a.view() {
            if !fits(&view, a.offset(), n, size, align) {
                return Err(err());
            }
            if a.data_type() == DataType::F32 {
                let stride = view.stride().unwrap_or(size);
                for item in bytes(&view, blob)[a.offset()..].chunks(stride).take(n) {
                    finite(&item[..size]).map_err(|_| {
                        invalid(format!(
                            "accessor {} contains a non-finite value",
                            a.index()
                        ))
                    })?;
                }
            }
        } else if a.sparse().is_none() || a.offset() != 0 {
            return Err(err());
        }
        if let Some(s) = a.sparse() {
            let (index, value) = (s.indices(), s.values());
            let index_size = index.index_type().size();
            if s.count() > n
                || index.view().stride().is_some()
                || value.view().stride().is_some()
                || !fits(
                    &index.view(),
                    index.offset(),
                    s.count(),
                    index_size,
                    index_size,
                )
                || !fits(&value.view(), value.offset(), s.count(), size, align)
            {
                return Err(err());
            }
            let mut prev = None;
            for raw in bytes(&index.view(), blob)[index.offset()..]
                .chunks_exact(index_size)
                .take(s.count())
            {
                let mut u = [0u8; 4];
                u[..index_size].copy_from_slice(raw);
                let pos = u32::from_le_bytes(u) as usize;
                if pos >= n || prev.is_some_and(|i| i >= pos) {
                    return Err(err());
                }
                prev = Some(pos);
            }
            if a.data_type() == DataType::F32 {
                finite(&bytes(&value.view(), blob)[value.offset()..][..s.count() * size])
                    .map_err(|_| err())?;
            }
        }
    }
    Ok(())
}

fn finite(bytes: &[u8]) -> Result<(), ()> {
    for word in bytes.chunks_exact(4) {
        if !f32::from_le_bytes([word[0], word[1], word[2], word[3]]).is_finite() {
            return Err(());
        }
    }
    Ok(())
}

/// Check header dimensions before allocating a decoder output. A texture
/// referenced more than once in the GLB can have multiple color spaces.
pub(super) fn images(doc: &Document, blob: &[u8]) -> io::Result<usize> {
    let mut decoded = 0usize;
    let limit = 128usize << 20;
    let mut sizes = Vec::with_capacity(doc.images().len());
    for img in doc.images() {
        let bad = |why: &str| invalid(format!("image {}: {why}", img.index()));
        let gltf::image::Source::View { view, mime_type } = img.source() else {
            return Err(bad("embed this image in the GLB"));
        };
        #[cfg(feature = "texture-import")]
        if mime_type == crate::pictures::MIME {
            let image = crate::pictures::Ktx::read(bytes(&view, blob))?;
            decoded += image.bytes();
            if decoded > limit {
                return Err(bad("images exceed 128 MiB"));
            }
            sizes.push(image.bytes());
            continue;
        }
        let format = match mime_type {
            "image/png" => ImageFormat::Png,
            "image/jpeg" => ImageFormat::Jpeg,
            _ => return Err(bad("use embedded PNG or JPEG")),
        };
        let data = bytes(&view, blob);
        if image::guess_format(data).ok() != Some(format) {
            return Err(bad("embedded data does not match the image type"));
        }
        let reader = || {
            let mut r = ImageReader::with_format(Cursor::new(data), format);
            let mut limits = Limits::default();
            limits.max_image_width = Some(4096);
            limits.max_image_height = Some(4096);
            limits.max_alloc = Some(limit as u64);
            r.limits(limits);
            r
        };
        let (width, height) = reader()
            .into_dimensions()
            .map_err(|e| bad(&e.to_string()))?;
        if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
            return Err(bad("use dimensions from 1 to 4096"));
        }
        let mut size = width as usize * height as usize * 4;
        if decoded + size > limit {
            return Err(bad("decoded images exceed 128 MiB"));
        }
        let pixels = reader().decode().map_err(|e| bad(&e.to_string()))?;
        size = size.max(pixels.as_bytes().len());
        decoded += size;
        if decoded > limit {
            return Err(bad("decoded images exceed 128 MiB"));
        }
        sizes.push(size);
    }
    let mut resident = 0usize;
    for texture in doc.textures() {
        let id = texture.source().index();
        resident += sizes
            .get(id)
            .ok_or_else(|| invalid(format!("missing texture image {id}")))?;
        if resident > limit {
            return Err(invalid(
                "texture bindings exceed 128 MiB. Share texture entries or resize the images.",
            ));
        }
    }
    Ok(resident)
}
