use std::path::Path;

use crate::{ext::PathExt, html::HtmlBuilder};

fn load_css() -> String {
    let mut res = String::new();
    Path::new("src/css").read_dir_recurse(&mut |path| {
        assert!(path.extension().unwrap() == "css");
        res.push_str(std::fs::read_to_string(path).unwrap().as_str());
        res.push('\n');
    });
    res
}

fn post_css(mut css: String) -> String {
    // we always do be transmaxxing
    css = css.replace("+transmax", "10s linear 2147483640s");
    // because im stupid lol
    assert!(!css.contains(".main"));
    css
}

const GRID_W: usize = 8;

// bad name. this is the neighbor row/col-indices for each direction
// struct DirectionIndices {
//     left: Option<usize>,
//     right: Option<usize>,
//     up: Option<usize>,
//     down: Option<usize>,
// }
// impl DirectionIndices {
//     fn iterate(&self) -> Vec<(String, Option<usize>)> {
//         vec![
//             ("left".into(), self.left),
//             ("right".into(), self.right),
//             ("up".into(), self.up),
//             ("down".into(), self.down),
//         ]
//     }
// }
// fn get_new_indices_from_row(row: usize) -> DirectionIndices {
//     DirectionIndices {
//         left: row,
//         right: row,
//     }
// }

struct Builder {}
impl Builder {
    fn build(self) -> (String, String) {
        let mut html_buf = String::new();
        let mut html = HtmlBuilder::from(&mut html_buf);
        let mut css = load_css();
        html.p_text("foo", "bar");
        self.emit_game(&mut html, &mut css);
        (html_buf, post_css(css))
    }
    fn emit_game(&self, html: &mut HtmlBuilder, css: &mut String) {
        html.div("outerest", |html| {
            html.div("game", |html| {
                //
                html.div("die", |html| {
                    html.buf().push_str("<h1>Thou Hast Died</h1>");
                });
                html.anchor_target("left");
                html.anchor_target("right");
                html.anchor_target("up");
                html.anchor_target("down");
                html.div("onload", |_| ());
                // self.emit_dbg_grid(html, css);
                self.emit_segments(html, css);
                // html.div("dbg", |html| {})
                html.p_text("debug", "FOO: ");
                html.div("bottom-box", |html| {
                    html.p_text("moveright", "Move :)");
                    html.a("", "#left", "left");
                    html.a("", "#right", "right");
                    html.a("", "#up", "up");
                    html.a("", "#down", "down");
                });
            });
        });
        // html.p_text("debug2", "FOO: ");
    }
    fn emit_dbg_grid(&self, html: &mut HtmlBuilder, css: &mut String) {
        html.div("dbggrid", |html| {
            // for i in 0..GRID_W*GRID_W {
            html.marker_hr((GRID_W * GRID_W) as usize);
            // }
        });
    }
    fn emit_segments(&self, html: &mut HtmlBuilder, css: &mut String) {
        html.div("segments", |html| {
            for row in 0..GRID_W as usize {
                html.div("row", |html| {
                    // TODO: we should "rework" this to absolutely minimize selector stress (ie figure out if/where we should use clasess to improve performance/decrease size)
                    for col in 0..GRID_W as usize {
                        html.div("", |html| {
                            html.marker_hr(1); // visual (> hr)
                            /* TODO: what does this div do???? */
                            html.div("", |html| {
                                html.marker_hr(1); // initiate move (> div > hr:first-child)
                                html.div("acc", |html |{ // accept move (> div > div:nth-child(2))
                                    // html.marker_hr(1); // accept move available (> div > div:nth-child(2) > hr:first-child)
                                    html.marker_hr(1); // accept move occupied  (> div > div:nth-child(2) > hr:first-child)
                                    html.marker_hr(1); // accept move apple  (> div > div:nth-child(2) > hr:last-child)
                                });
                                html.marker_hr(1); // clear!! (> div > hr:nth-child(3))
                                html.div("spiin", |html| {
                                    /* use hr here after first-child thingy bug fixme is fixed*/
                                    html.div("", |_|());
                                }); // (> div > div:nth-child(4))
                                let index = row * GRID_W + col;
                                css.push_str(&format!(
                                    r#"
                                    .row:nth-child({0}) > div:nth-child({1}) > div > div:nth-child(4) > div {{
                                        transform: rotate({2}deg);
                                    }}
                                "#,
                                    row + 1,
                                    col + 1,
                                    (index as f32 / (GRID_W * GRID_W) as f32) * 360.0
                                ));
                            });
                        });
                    }
                });
            }
            // NOTE: we assume GRID_W is width AND height here
            // TODO: move combining can happen here!! but might be more trouble than it's work
            // let mut die_rules = Vec::new()
            for index in 0..GRID_W as usize {
                let add_col_handler = |dir_sel: &str, val: Option<usize>, css: &mut String| {
                    if let Some(val) = val {
                        css.push_str(&format!(
                            r##"
                                .game:has({2}):has(.row > div:nth-child({0}) > div > hr:first-child:hover) .row > div:nth-child({1}) > div > div:nth-child(2) {{
                                    max-height: 500vh;
                                }}
                            "##,
                            index + 1, val + 1, dir_sel
                        ));
                    } else {
                        css.push_str(&format!(
                            r##"
                                .game:has({1}):has(.row > div:nth-child({0}) > div > hr:first-child:hover) .die {{
                                    transition: 0s; transform: scale(1.0);
                                }}
                            "##,
                            index + 1, dir_sel
                        ));
                    }
                };
                let add_row_handler = |dir_sel: &str, val: Option<usize>, css: &mut String| {
                    if let Some(val) = val {
                        css.push_str(&format!(
                            r##"
                                .game:has({2}):has(.row:nth-child({0}) > div > div > hr:first-child:hover) .row:nth-child({1}) > div > div > div:nth-child(2) {{
                                    transition: max-height 0s;
                                }}
                            "##,
                                index + 1, val + 1, dir_sel
                        ));
                    } else {
                        css.push_str(&format!(
                            r##"
                                .game:has({1}):has(.row:nth-child({0}) > div > div > hr:first-child:hover) .die {{
                                    transition: 0s; transform: scale(1.0);
                                }}
                            "##,
                                index + 1, dir_sel
                        ));

                    }
                };
                add_col_handler(":is(.up:target, .down:target)", Some(index), css);
                add_row_handler(":is(.left:target, .right:target)", Some(index), css);

                add_col_handler(".left:target", index.checked_sub(1), css);
                add_col_handler(".right:target", if index == GRID_W as usize - 1 { None } else { Some(index + 1) }, css);

                add_row_handler(".up:target", index.checked_sub(1), css);
                add_row_handler(".down:target", if index == GRID_W as usize - 1 { None } else { Some(index + 1) }, css);
            }
            // for i in 0..(GRID_W * GRID_W) as usize {

            //     css.push_str(&format!(
            //         r##"
            //         .game:has(.segments > div:nth-child({0}) > div > hr:first-child:hover) .segments > div:nth-child({1}) > div > hr:first-child:hover {{

            //         }}
            //     "##,
            //         i + 1, i + 2 /* fix this!! */
            //     ));
            // }
        });
    }
}

pub fn build() -> (String, String) {
    let builder = Builder {};
    builder.build()
}
