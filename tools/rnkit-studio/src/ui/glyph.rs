//! An original 20 unit vector icon set for RNKit Studio. Draw at the
//! requested size so paths remain sharp on the window's current display.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Logo,
    Image,
    Cube,
    Sphere,
    Cylinder,
    Rect,
    Disc,
    Folder,
    Tree,
    Project,
    Inspect,
    Link,
    Unlink,
    Plus,
    Close,
    Previous,
    Next,
    Down,
    Undo,
    Redo,
    Save,
    Copy,
    Trash,
    Eye,
    Hidden,
    Play,
    Pause,
    Step,
    Stop,
    Move,
    Rotate,
    Scale,
    Orbit,
    Pan,
    Grid,
    Paintbrush,
    PaintBox,
    Bucket,
    Eraser,
    Eyedropper,
    Magnet,
    Display,
    Phone,
    RotateScreen,
    Guides,
    ZoomIn,
    ZoomOut,
    Frame,
    Home,
    Maximize,
    Restore,
    Sync,
    Download,
    Upload,
    Search,
    Console,
    Material,
    Motion,
    Route,
    Waypoint,
    Sound,
    Light,
    Scene,
    Game,
    Check,
    Bounds,
    Combined,
    Clock,
    File,
}

pub(super) fn shape_icon(shape: Option<Shape>) -> Glyph {
    match shape {
        Some(Shape::Box) => Glyph::Cube,
        Some(Shape::Sphere) => Glyph::Sphere,
        Some(Shape::Cylinder) => Glyph::Cylinder,
        Some(Shape::Disc) => Glyph::Disc,
        Some(Shape::Rectangle) => Glyph::Rect,
        None => Glyph::Folder,
    }
}
pub(super) fn glyph(which: Glyph, size: u16, color: Color) -> Canvas {
    dynamic(move || which, size, move || color)
}
pub(super) fn dynamic(
    which: impl Fn() -> Glyph + 'static,
    size: u16,
    color: impl Fn() -> Color + 'static,
) -> Canvas {
    canvas()
        .dimensions(size, size)
        .draw(move |d| paint(d, which(), color()))
}
fn paint(d: &mut Drawing, which: Glyph, color: Color) {
    use Glyph::*;
    let s = d.width() / 20.;
    let pen = (1.55 * s).clamp(1.05, 2.1);
    let pt = |x: f32, y: f32| (x * s, y * s);
    let path = |d: &mut Drawing, points: &[(f32, f32)]| {
        d.stroke(color, pen, |p| {
            for (i, &(x, y)) in points.iter().enumerate() {
                if i == 0 {
                    p.move_to(x * s, y * s);
                } else {
                    p.line_to(x * s, y * s);
                }
            }
        });
    };
    let poly = |d: &mut Drawing, c: Color, points: &[(f32, f32)]| {
        d.fill(c, |p| {
            for (i, &(x, y)) in points.iter().enumerate() {
                if i == 0 {
                    p.move_to(x * s, y * s);
                } else {
                    p.line_to(x * s, y * s);
                }
            }
            p.close();
        });
    };
    let line = |d: &mut Drawing, a, b| d.line(a, b, color, pen);
    let ring = |d: &mut Drawing, x: f32, y: f32, r: f32| {
        d.stroke(color, pen, |p| p.circle(x * s, y * s, r * s))
    };
    let rect = |d: &mut Drawing, x: f32, y: f32, w: f32, h: f32, r: f32| {
        d.stroke(color, pen, |p| {
            p.rounded_rect(x * s, y * s, w * s, h * s, r * s)
        })
    };
    match which {
        Display => {
            rect(d, 1.5, 3., 17., 11.5, 2.);
            line(d, pt(10., 14.5), pt(10., 17.5));
            line(d, pt(6., 17.5), pt(14., 17.5));
        }
        Phone => {
            rect(d, 4.8, 1.4, 10.4, 17.2, 2.4);
            line(d, pt(8.3, 15.8), pt(11.7, 15.8));
        }
        RotateScreen => {
            path(d, &[(2., 9.), (2., 4.), (7., 4.)]);
            path(d, &[(4.8, 1.5), (7.3, 4.), (4.8, 6.5)]);
            path(d, &[(18., 11.), (18., 16.), (13., 16.)]);
            path(d, &[(15.2, 13.5), (12.7, 16.), (15.2, 18.5)]);
            path(
                d,
                &[(4., 11.9), (11.9, 4.), (16., 8.1), (8.1, 16.), (4., 11.9)],
            );
        }
        Guides => {
            rect(d, 2., 3., 16., 14., 1.8);
            rect(d, 5.4, 6.2, 9.2, 7.6, 0.8);
        }
        Bounds => {
            rect(d, 3., 5., 14., 10., 1.);
            for x in [3., 17.] {
                for y in [5., 15.] {
                    d.fill_rect((x - 2.) * s, (y - 2.) * s, 4. * s, 4. * s, color);
                }
            }
        }
        Combined => {
            ring(d, 10., 10., 6.);
            line(d, pt(2., 10.), pt(18., 10.));
            line(d, pt(10., 2.), pt(10., 18.));
            d.fill_rect(7.7 * s, 7.7 * s, 4.6 * s, 4.6 * s, color);
        }
        Logo => {
            poly(
                d,
                AMBER,
                &[
                    (1., 5.),
                    (10., 0.5),
                    (19., 5.),
                    (14.5, 7.3),
                    (10., 5.),
                    (5.6, 7.3),
                ],
            );
            poly(
                d,
                Color::rgb(251, 139, 68),
                &[
                    (1., 7.),
                    (5., 9.),
                    (5., 13.2),
                    (9., 15.4),
                    (9., 19.6),
                    (1., 15.4),
                ],
            );
            poly(
                d,
                AMBER,
                &[
                    (7., 10.),
                    (19., 7.),
                    (19., 15.4),
                    (11., 19.6),
                    (11., 15.4),
                    (15., 13.2),
                    (15., 11.9),
                    (10.5, 13.2),
                ],
            );
        }
        Cube | Scene | Project => {
            path(
                d,
                &[
                    (10., 1.5),
                    (17.6, 5.6),
                    (17.6, 14.3),
                    (10., 18.5),
                    (2.4, 14.3),
                    (2.4, 5.6),
                    (10., 1.5),
                ],
            );
            path(d, &[(2.4, 5.6), (10., 9.8), (17.6, 5.6)]);
            line(d, pt(10., 9.8), pt(10., 18.3));
            if which == Project {
                line(d, pt(6., 3.7), pt(13.5, 7.7));
            }
        }
        Sphere => {
            ring(d, 10., 10., 7.8);
            d.stroke(color, pen * 0.78, |p| {
                p.move_to(10. * s, 2.3 * s);
                p.cubic_to(4.6 * s, 5. * s, 4.6 * s, 15. * s, 10. * s, 17.7 * s);
                p.move_to(10. * s, 2.3 * s);
                p.cubic_to(15.4 * s, 5. * s, 15.4 * s, 15. * s, 10. * s, 17.7 * s);
                p.move_to(2.3 * s, 9. * s);
                p.quad_to(10. * s, 15. * s, 17.7 * s, 9. * s);
            });
        }
        Cylinder => {
            d.stroke(color, pen, |p| {
                p.move_to(3.3 * s, 5. * s);
                p.cubic_to(3.3 * s, s, 16.7 * s, s, 16.7 * s, 5. * s);
                p.cubic_to(16.7 * s, 9. * s, 3.3 * s, 9. * s, 3.3 * s, 5. * s);
                p.line_to(3.3 * s, 15. * s);
                p.cubic_to(3.3 * s, 19. * s, 16.7 * s, 19. * s, 16.7 * s, 15. * s);
                p.line_to(16.7 * s, 5. * s);
            });
        }
        Rect => rect(d, 2., 4., 16., 12., 1.4),
        Disc => ring(d, 10., 10., 7.5),
        Folder => path(
            d,
            &[
                (1.7, 16.5),
                (1.7, 4.),
                (8., 4.),
                (10., 6.3),
                (18.3, 6.3),
                (18.3, 16.5),
                (1.7, 16.5),
            ],
        ),
        Tree => {
            rect(d, 2., 2., 6., 5., 1.);
            rect(d, 10., 12., 8., 5., 1.);
            path(d, &[(5., 7.), (5., 14.5), (10., 14.5)]);
        }
        Inspect => {
            for (y, x) in [(4., 7.), (10., 14.), (16., 9.)] {
                line(d, pt(2., y), pt(x - 2., y));
                line(d, pt(x + 2., y), pt(18., y));
                ring(d, x, y, 1.9);
            }
        }
        Link | Unlink => {
            d.stroke(color, pen, |p| {
                p.move_to(8. * s, 7. * s);
                p.line_to(11.5 * s, 3.5 * s);
                p.cubic_to(15. * s, 0., 20. * s, 5. * s, 16.5 * s, 8.5 * s);
                p.line_to(13. * s, 12. * s);
                p.move_to(12. * s, 13. * s);
                p.line_to(8.5 * s, 16.5 * s);
                p.cubic_to(5. * s, 20. * s, 0., 15. * s, 3.5 * s, 11.5 * s);
                p.line_to(7. * s, 8. * s);
            });
            if which == Link {
                line(d, pt(6.6, 13.4), pt(13.4, 6.6));
            } else {
                line(d, pt(3., 3.), pt(17., 17.));
            }
        }
        Plus => {
            line(d, pt(3., 10.), pt(17., 10.));
            line(d, pt(10., 3.), pt(10., 17.));
        }
        Close => {
            line(d, pt(4., 4.), pt(16., 16.));
            line(d, pt(4., 16.), pt(16., 4.));
        }
        Check => path(d, &[(3., 10.), (8., 15.), (17., 5.)]),
        Previous => path(d, &[(12.5, 4.), (6.5, 10.), (12.5, 16.)]),
        Next => path(d, &[(7.5, 4.), (13.5, 10.), (7.5, 16.)]),
        Down => path(d, &[(4., 7.), (10., 13.), (16., 7.)]),
        Undo | Redo => {
            let x = |v| if which == Redo { 20. - v } else { v };
            path(d, &[(x(8.), 3.), (x(3.), 8.), (x(8.), 13.)]);
            d.stroke(color, pen, |p| {
                p.move_to(x(3.5) * s, 8. * s);
                p.line_to(x(11.) * s, 8. * s);
                p.quad_to(x(17.) * s, 8. * s, x(17.) * s, 16. * s);
            });
        }
        Save => {
            path(
                d,
                &[
                    (2.5, 2.5),
                    (14., 2.5),
                    (17.5, 6.),
                    (17.5, 17.5),
                    (2.5, 17.5),
                    (2.5, 2.5),
                ],
            );
            path(d, &[(6., 2.5), (6., 7.5), (13., 7.5), (13., 2.5)]);
            rect(d, 6., 11., 8., 6.5, 1.);
        }
        Copy => {
            rect(d, 7., 7., 10.7, 10.7, 1.7);
            path(
                d,
                &[(5., 13.), (2.3, 13.), (2.3, 2.3), (13., 2.3), (13., 5.)],
            );
        }
        Trash => {
            path(d, &[(4., 6.), (5.2, 17.5), (14.8, 17.5), (16., 6.)]);
            line(d, pt(2., 5.), pt(18., 5.));
            line(d, pt(7., 2.3), pt(13., 2.3));
        }
        Eye | Hidden => {
            d.stroke(color, pen, |p| {
                p.move_to(1.4 * s, 10. * s);
                p.quad_to(10. * s, -2. * s, 18.6 * s, 10. * s);
                p.quad_to(10. * s, 22. * s, 1.4 * s, 10. * s);
            });
            if which == Eye {
                d.fill_circle(10. * s, 10. * s, 2.6 * s, color);
            } else {
                line(d, pt(3., 2.5), pt(17., 17.5));
            }
        }
        Play => poly(d, color, &[(5., 2.6), (17.4, 10.), (5., 17.4)]),
        Pause => {
            for x in [4., 12.] {
                d.fill_rect(x * s, 3. * s, 4. * s, 14. * s, color);
            }
        }
        Step => {
            poly(d, color, &[(3., 3.), (13., 10.), (3., 17.)]);
            d.fill_rect(14. * s, 3. * s, 2.6 * s, 14. * s, color);
        }
        Stop => d.fill(color, |p| {
            p.rounded_rect(3.8 * s, 3.8 * s, 12.4 * s, 12.4 * s, 1.4 * s)
        }),
        Move => {
            for (x, y) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                line(d, pt(10., 10.), pt(10. + x * 8., 10. + y * 8.));
                let a = (10. + x * 5., 10. + y * 5.);
                path(
                    d,
                    &[
                        (a.0 - y * 3., a.1 + x * 3.),
                        (10. + x * 8., 10. + y * 8.),
                        (a.0 + y * 3., a.1 - x * 3.),
                    ],
                );
            }
        }
        Rotate | Sync => {
            d.stroke(color, pen, |p| {
                p.move_to(17. * s, 9. * s);
                p.cubic_to(16. * s, 0., 3. * s, 0., 2.6 * s, 9. * s);
                p.move_to(3. * s, 11. * s);
                p.cubic_to(4. * s, 20. * s, 17. * s, 20. * s, 17.4 * s, 11. * s);
            });
            path(d, &[(12., 8.5), (17.5, 9.), (18., 3.5)]);
            if which == Sync {
                path(d, &[(8., 11.5), (2.5, 11.), (2., 16.5)]);
            }
        }
        Scale => {
            rect(d, 2.4, 10., 7.6, 7.6, 1.);
            path(d, &[(3., 8.), (3., 3.), (17., 3.), (17., 17.), (12., 17.)]);
            line(d, pt(7.5, 12.5), pt(17., 3.));
        }
        Orbit => {
            ring(d, 10., 10., 6.5);
            d.stroke(color, pen, |p| {
                p.move_to(s, 12. * s);
                p.cubic_to(s, 7. * s, 19. * s, 3. * s, 19. * s, 8. * s);
                p.cubic_to(19. * s, 13. * s, s, 17. * s, s, 12. * s);
            });
        }
        Pan => path(
            d,
            &[
                (6., 10.),
                (6., 4.),
                (8., 4.),
                (8.5, 8.),
                (9., 1.8),
                (11., 1.8),
                (11.5, 8.),
                (12.5, 3.5),
                (14.4, 4.),
                (14., 9.),
                (16., 6.),
                (17.5, 7.),
                (16., 14.),
                (14., 18.),
                (7., 18.),
                (2., 10.),
                (3.5, 9.),
                (6., 12.),
            ],
        ),
        Paintbrush => {
            path(
                d,
                &[
                    (8., 11.),
                    (13.5, 3.5),
                    (16.5, 2.5),
                    (17.5, 4.),
                    (17., 6.),
                    (10., 13.),
                ],
            );
            poly(
                d,
                color,
                &[
                    (2., 17.),
                    (4., 15.),
                    (5., 12.),
                    (7., 11.5),
                    (9., 13.),
                    (8., 16.),
                    (6., 17.5),
                ],
            );
        }
        PaintBox => {
            rect(d, 3., 3., 14., 14., 1.5);
            line(d, pt(4., 9.), pt(9., 4.));
            line(d, pt(4., 14.), pt(14., 4.));
            line(d, pt(8., 16.), pt(16., 8.));
            line(d, pt(13., 16.), pt(16., 13.));
        }
        Bucket => {
            path(d, &[(2., 11.), (9., 4.), (15., 10.), (8., 17.), (2., 11.)]);
            line(d, pt(5., 2.), pt(10., 8.));
            line(d, pt(3., 10.), pt(15., 10.));
            poly(
                d,
                color,
                &[
                    (16.5, 11.),
                    (18.5, 15.),
                    (18., 17.),
                    (15.5, 17.),
                    (14.8, 15.),
                ],
            );
        }
        Eraser => {
            path(
                d,
                &[
                    (3., 12.),
                    (12., 3.),
                    (17.5, 8.5),
                    (9., 17.),
                    (7., 17.),
                    (3., 12.),
                ],
            );
            line(d, pt(7., 8.), pt(12.5, 13.5));
            line(d, pt(8., 17.), pt(18., 17.));
        }
        Eyedropper => {
            path(d, &[(11., 6.), (4., 13.), (3., 17.), (7., 16.), (14., 9.)]);
            line(d, pt(9., 4.5), pt(15.5, 11.));
            poly(
                d,
                color,
                &[(10.5, 6.), (14.5, 2.), (17., 2.5), (18., 5.), (14., 9.5)],
            );
        }
        Grid => {
            rect(d, 2.5, 2.5, 15., 15., 1.);
            for v in [7.5, 12.5] {
                line(d, pt(v, 2.5), pt(v, 17.5));
                line(d, pt(2.5, v), pt(17.5, v));
            }
        }
        Magnet => {
            d.stroke(color, 2.8 * s, |p| {
                p.move_to(4. * s, 3. * s);
                p.line_to(4. * s, 11. * s);
                p.cubic_to(4. * s, 19. * s, 16. * s, 19. * s, 16. * s, 11. * s);
                p.line_to(16. * s, 3. * s);
            });
        }
        ZoomIn | ZoomOut | Search => {
            ring(d, 8.3, 8.3, 5.9);
            line(d, pt(12.8, 12.8), pt(18., 18.));
            if which != Search {
                line(d, pt(5., 8.3), pt(11.6, 8.3));
            }
            if which == ZoomIn {
                line(d, pt(8.3, 5.), pt(8.3, 11.6));
            }
        }
        Frame | Maximize | Restore => {
            for (x, y) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
                let (n, k) = if which == Restore {
                    (3., 7.5)
                } else {
                    (7.4, 2.2)
                };
                path(
                    d,
                    &[
                        (10. + x * k, 10. + y * n),
                        (10. + x * n, 10. + y * n),
                        (10. + x * n, 10. + y * k),
                    ],
                );
            }
            if which == Frame {
                ring(d, 10., 10., 2.7);
            }
        }
        Home => {
            path(d, &[(1., 9.), (10., 2.), (19., 9.)]);
            path(d, &[(4., 7.), (4., 17.), (16., 17.), (16., 7.)]);
        }
        Upload | Download => {
            let y = |v| if which == Download { v } else { 15. - v };
            line(d, pt(10., y(2.)), pt(10., y(13.)));
            path(d, &[(5., y(8.)), (10., y(13.)), (15., y(8.))]);
            path(d, &[(3., 13.), (3., 17.), (17., 17.), (17., 13.)]);
        }
        Console => {
            path(d, &[(3., 4.), (9., 10.), (3., 16.)]);
            line(d, pt(10., 16.), pt(18., 16.));
        }
        Material => {
            ring(d, 10., 10., 7.5);
            d.fill_circle(12.5 * s, 7. * s, 2.3 * s, color);
            path(d, &[(4., 14.), (8., 14.), (12., 12.)]);
        }
        Sound => {
            for (x, h) in [(2., 2.), (6., 5.), (10., 8.), (14., 4.), (18., 2.)] {
                line(d, pt(x, 10. - h), pt(x, 10. + h));
            }
        }
        Light => {
            ring(d, 10., 10., 3.6);
            for (x, y) in [(1., 0.), (0., 1.), (0.71, 0.71), (0.71, -0.71)] {
                for side in [-1., 1.] {
                    let at = |r: f32| pt(10. + x * r * side, 10. + y * r * side);
                    line(d, at(6.2), at(8.8));
                }
            }
        }
        Motion => path(
            d,
            &[
                (1., 10.),
                (5., 10.),
                (8., 3.),
                (12., 17.),
                (15., 10.),
                (19., 10.),
            ],
        ),
        Game => {
            rect(d, 1.6, 2.6, 16.8, 12., 2.);
            line(d, pt(6., 17.6), pt(14., 17.6));
            poly(d, color, &[(8., 5.), (13.5, 8.5), (8., 12.)]);
        }
        Route => {
            path(d, &[(5.4, 13.5), (9., 6.5)]);
            path(d, &[(11.5, 6.5), (15., 12.)]);
            ring(d, 4., 16., 2.35);
            ring(d, 10., 4., 2.35);
            ring(d, 16., 14.5, 2.35);
        }
        Waypoint => {
            ring(d, 10., 10., 6.);
            d.fill_circle(10. * s, 10. * s, 2. * s, color);
            for (a, b) in [(1., 4.), (16., 19.)] {
                line(d, pt(a, 10.), pt(b, 10.));
                line(d, pt(10., a), pt(10., b));
            }
        }
        Image => {
            path(d, &[(2., 3.), (18., 3.), (18., 17.), (2., 17.), (2., 3.)]);
            path(
                d,
                &[(2., 14.), (7., 9.), (11., 13.), (14., 10.), (18., 14.)],
            );
            ring(d, 13., 6.7, 1.3);
        }
        Clock => {
            ring(d, 10., 10., 7.8);
            path(d, &[(10., 4.), (10., 10.), (14., 12.)]);
        }
        File => {
            path(
                d,
                &[
                    (4., 2.),
                    (12., 2.),
                    (16., 6.),
                    (16., 18.),
                    (4., 18.),
                    (4., 2.),
                ],
            );
            path(d, &[(12., 2.), (12., 6.), (16., 6.)]);
            line(d, pt(7., 10.), pt(13., 10.));
            line(d, pt(7., 13.), pt(13., 13.));
        }
    }
}
