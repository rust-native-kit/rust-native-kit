//! Offline import of a finite Tiled tile layer or LDtk IntGrid. The first
//! seven gameplay values have the same meaning in both authoring tools.
//! Never follow external asset paths or execute code from a map.
use crate::Level;
use serde_json::Value;
const TILES: &[u8] = b".#*!S=/";
pub const LIMIT: u64 = 16 * 1024 * 1024;
fn array<'a>(obj: &'a Value, field: &str) -> Result<&'a [Value], String> {
    obj[field]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing {field} array"))
}
fn dim(obj: &Value, field: &str) -> Result<usize, String> {
    obj[field]
        .as_u64()
        .filter(|x| (1..=128).contains(x))
        .map(|n| n as usize)
        .ok_or_else(|| format!("{field} must be between 1 and 128"))
}
fn unique<'a>(layers: &'a [Value], key: &str, name: &str) -> Result<&'a Value, String> {
    let mut found = layers.iter().filter(|x| x[key].as_str() == Some(name));
    let layer = found
        .next()
        .ok_or_else(|| format!("cannot find {key} {name:?}"))?;
    if found.next().is_some() {
        return Err(format!("ambiguous {key} {name:?}"));
    }
    Ok(layer)
}
/// Select a top-level Tiled layer or an LDtk IntGrid. A multi-level LDtk
/// project needs an explicit level identifier. All coordinates are cells.
pub fn import(bytes: &[u8], layer: &str, level: Option<&str>) -> Result<Level, String> {
    if bytes.len() as u64 > LIMIT {
        return Err("map exceeds 16 MiB".into());
    }
    let map: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let (width, height, cells, first) = if map.get("layers").is_some() {
        if level.is_some() {
            return Err("level selection is for LDtk projects".into());
        }
        if map["orientation"] != "orthogonal" || map["infinite"] == true {
            return Err("expected a finite orthogonal Tiled map".into());
        }
        let data = unique(array(&map, "layers")?, "name", layer)?;
        if data["type"] != "tilelayer" || data.get("chunks").is_some() || data["data"].is_string() {
            return Err("export a tile layer as a JSON array without compression".into());
        }
        if ["x", "y", "offsetx", "offsety"]
            .iter()
            .any(|k| data[*k].as_f64().unwrap_or(0.) != 0.)
        {
            return Err("align the gameplay layer to the map origin".into());
        }
        let sets = array(&map, "tilesets")?;
        if sets.len() != 1 {
            return Err("the gameplay export requires one tileset".into());
        }
        let first = sets[0]["firstgid"]
            .as_u64()
            .filter(|&x| x > 0 && x <= 0x0fff_ffff)
            .ok_or("invalid firstgid")?;
        (
            dim(data, "width")?,
            dim(data, "height")?,
            array(data, "data")?,
            first,
        )
    } else {
        let record = if let Some(levels) = map["levels"].as_array() {
            if let Some(name) = level {
                unique(levels, "identifier", name)?
            } else if levels.len() == 1 {
                &levels[0]
            } else {
                return Err("choose an LDtk level with --level".into());
            }
        } else {
            if level.is_some_and(|id| map["identifier"] != id) {
                return Err("unexpected LDtk level".into());
            }
            &map
        };
        let data = unique(array(record, "layerInstances")?, "__identifier", layer)?;
        if data["__type"] != "IntGrid" {
            return Err("expected an LDtk IntGrid".into());
        }
        (
            dim(data, "__cWid")?,
            dim(data, "__cHei")?,
            array(data, "intGridCsv")?,
            1,
        )
    };
    if cells.len() != width * height {
        return Err(format!(
            "expected {} cells, got {}",
            width * height,
            cells.len()
        ));
    }
    let mut rows = Vec::with_capacity(height);
    for (y, row) in cells.chunks_exact(width).enumerate() {
        let mut text = String::with_capacity(width);
        for (x, cell) in row.iter().enumerate() {
            let id = cell
                .as_u64()
                .ok_or_else(|| format!("invalid value at ({x}, {y})"))?;
            let glyph = if id == 0 {
                Some(b'.')
            } else {
                id.checked_sub(first)
                    .and_then(|i| TILES.get(1..)?.get(usize::try_from(i).ok()?).copied())
            }
            .ok_or_else(|| format!("unsupported tile {id} at ({x}, {y})"))?;
            text.push(char::from(glyph));
        }
        rows.push(text)
    }
    let map = Level {
        version: 1,
        rows,
        values: Default::default(),
    };
    map.validate()?;
    Ok(map)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn tiled() -> Value {
        json!({"orientation":"orthogonal","infinite":false,"layers":[{"type":"tilelayer","width":7,"height":1,"data":[0,10,11,12,13,14,15],"name":"Gameplay"}],"tilesets":[{"firstgid":10}]})
    }
    #[test]
    fn same_tiles_from_tiled_and_ldtk() {
        let map = import(tiled().to_string().as_bytes(), "Gameplay", None).unwrap();
        let src=json!({"levels":[{"identifier":"Other"},{"identifier":"Garden","layerInstances":[{"__identifier":"Gameplay","__type":"IntGrid","__cWid":7,"__cHei":1,"intGridCsv":[0,1,2,3,4,5,6]}]}]}).to_string();
        assert!(import(src.as_bytes(), "Gameplay", None).is_err());
        assert_eq!(
            map,
            import(src.as_bytes(), "Gameplay", Some("Garden")).unwrap()
        );
        assert_eq!(map.rows, [".#*!S=/"]);
    }
    #[test]
    fn unsupported_features_are_errors_not_silently_lost() {
        let mut map = tiled();
        map["infinite"] = true.into();
        assert!(import(map.to_string().as_bytes(), "Gameplay", None).is_err());
        map["infinite"] = false.into();
        map["layers"][0]["data"][2] = json!(0x8000000bu32);
        assert!(
            import(map.to_string().as_bytes(), "Gameplay", None)
                .unwrap_err()
                .contains("(2, 0)")
        );
    }
}
