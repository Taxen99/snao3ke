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

const GRID_W: i32 = 8;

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
                html.div("onload", |_| ());
                self.emit_dbg_grid(html, css);
                self.emit_segments(html, css);
                // html.div("dbg", |html| {})
                html.p_text("debug", "FOO: ");
                html.p_text("moveright", "Moveright :)");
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
                    for col in 0..GRID_W as usize {
                        html.div("", |html| {
                            html.marker_hr(1); // visual (> hr)
                            html.div("", |html| {
                                html.marker_hr(1); // initiate move (> div > hr:first-child)
                                html.marker_hr(1); // accept move (> div > hr:nth-child(2))
                                html.marker_hr(1); // clear!! (> div > hr:nth-child(3))
                            });
                        });
                    }
                });
                // NOTE: we assume GRID_W is width AND height here
                css.push_str(&format!(
                    r##"
                        .game:has(.row > div:nth-child({0}) > div > hr:first-child:hover) .row > div:nth-child({1}) > div > hr:nth-child(2) {{
                            max-height: 500vh;
                        }}
                    "##,
                        row + 1, row + 2 /* fix this!! NOTE: row here is actually col */
                ));
                css.push_str(&format!(
                    r##"
                        .game:has(.row:nth-child({0}) > div > div > hr:first-child:hover) .row:nth-child({1}) > div > div > hr:nth-child(2) {{
                            transition: max-height 0s;
                        }}
                    "##,
                        row + 1, row + 1 /* fix this!! */
                ));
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
