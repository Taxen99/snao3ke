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

const GRID_W: usize = 12;

const WALL_DEATH_MESSAGES: &[&str] = &[
    "You died - of <b>Wall</b>. How will you ever recover from such an embarrassment.",
    "The wall was wearing a really cute bow tie, and it was blushing at you profusely. Without thinking, you rammed yourself into its sweet but deadly embrace. Long live love.",
    "Once upon a time there was a big wall called Big Wall. This is the wall that you just ran into. You ran into Big Wall and died. Isn't that just profound?",
    "I really hope you appreciate these death messages - that I took the time to write out <i>several</i> short snippets for you to see everytime you got hit in the head by Big Wall.",
    "Why are walls so irresistably cute. It's a hazard! We need to make walls ugly again.",
    "When Big Wall says, 'please ram your head into my wall i prommy it wont kill you,' you mustn't listen. The Walls are decievers!",
    "You looked at your reflection in the wall and died of embarrassment. Embarrassing!!",
    "When you think of Walls, you probably think of cute, lovable little stones. This is <b>WRONG</b>. Walls are deadly and need to be erradicated!",
    "No matter how tough one may be, the intimidating power of <i>Wall</i> will always win.",
    "Ah, looks like you ran into a wall. <i>Did you know that running into walls is bad for your health?</i> This is because walls are made of stone, and will rapidly deaccelerate you upon impact, resulting in minor head trauma and major character death.",
    "Fucking Walls, am I right?",
    "You asked the wall out on a date. You literally died of of embarrasment.",
    "What if the wall is just another part of you, and by trying to date the wall, you are actually commiting the <b>crime</b> of incest and are partaking the godless activity known as pro-shopping. <i>(just think of the clothes!)</i>",
    "Are you high, because you just fell of a wall.",
    "Are you into me, because you just rammed your head into a wall. (what that doesn't make sense? no you don't make sense!)",
    "When no one is there to kill you - Wall is there to kill you.",
    "Secret ending: You asked Wall out on a date and it said yes!!! Now you are married and have 3 children. This is the mostest happiest outcomest everest.",
];

const SELFCEST_DEATH_MESSAGES: &[&str] = &[
    "You tried to ask your tail out on a date, but it already had a partner :(:(:(",
    "Selfcest always seemed like a good idea, until you saw that your self had a <i>lot</i> of teeth and was really scary and tried to bite your head off. In an unfortunate turn of events, it succeded.",
    "The powerful jaws of your tail snapped your head off.",
    "You killed yourself. Uh oh.",
    "You cheated on the Wall with your own tail. There were lot's of kisses, but then Wall came back for revenge.",
    "You died. Too bad! Try again <sup>Try again...</sup>",
    "'you're soo cute,' your tail said. 'you too im so in luv with u bro' you replied. As the inevitable onset of late stage Yaoi threatened to corrupt this beautiful game of snake, the surrounding presence of Wall killed you both.",
    "You found the secret-est messege. Either you got really lucky or you played <i>wayyyy</i> to much snake. In any case, you should brag to your friends.",
    "When life gives you lemons, don't ram your head into your butt. It won't end well.",
    "Why live when you can have say gex with your tail. This is the question that every philosofer <sup>(that is how you spell that word)</sup> ponders on their death bed.",
    "Owo uwu.",
    "'Mjau', said your tail. 'Jag älskar dig,' said another portion of your tail. Enthralled by the beautiful words, you approached with abandon - and died a gruesome death.",
    "Why, in this cruel world, does selfcest always end in death. Can't we ship in peace!?",
    "When ramming yourself, take care not to accidentally die. Doing so is considered to be bad practice and will anger your local catholic priest.",
    "The Pope died so selfcest could prosper! Long live snakeXsnake-tail shipping!",
    "Do you think tails are cute, because you just walked straight into one. Leave a 300-word essay in the comments if you agree.",
    "You tried to return to warm embrace of you wife (also known as the part of you body that isn't your head) but instead of her lovely eyes, you found the cold stare of a Mimic! It swallowed you whole.",
    "Your tail is genderfluid. This is because <i>tail</i> is Greek for Yaoi, but is also Greek for Yuri. The more you Greek.",
    "Fun fact: When designing <i>Snake</i>, acclaimed videos game composer Tony Gaster coined the term <i>selfcest</i> to describe the action of the reaction of the subactionary intensity often found while digging in a garbage can late at night; thus concluding the trilogy of fashion-tales (straight-from-the-source) that had made his career.",
    "Your tail called you cute and TheN YoU KIssSEd!! Everyone lived happily ever after. Except for the part where you died but that's a 'detaljfråga'",
    "Secret ending: After marrying Wall, you asked it and your tail if they wanted to be in a poly relationship with you and they said yes. Now your a happy throuple.",
];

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
        self.emit_game(&mut html, &mut css);
        (html_buf, post_css(css))
    }
    fn emit_game(&self, html: &mut HtmlBuilder, css: &mut String) {
        html.div("outerest", |html| {
            html.div("game", |html| {
                //
                self.emit_death(html, css);
                html.anchor_target("left");
                html.anchor_target("right");
                html.anchor_target("up");
                html.anchor_target("down");
                // self.emit_dbg_grid(html, css);
                self.emit_segments(html, css);
                // html.div("dbg", |html| {})
                html.div("bottom-box", |html| {
                    html.p_text("moveright", "Move :)");
                    html.p("pm mleft", |html| html.a("", "#left", "left"));
                    html.p("pm mright", |html| html.a("", "#right", "right"));
                    html.p("pm mup", |html| html.a("", "#up", "up"));
                    html.p("pm mdown", |html| html.a("", "#down", "down"));
                    html.div("onload", |html| html.p_text("", "Hover to begin"));
                });
            });
        });
        // html.p_text("debug2", "FOO: ");
    }
    fn emit_death(&self, html: &mut HtmlBuilder, css: &mut String) {
        html.div("die", |html| {
            html.buf().push_str("<h1>Thou Hast Died</h1>");
            let possible_endings = "abcdefghijklmnopqrstuvwxyz0123456789-_";
            html.div("die-message-wall die-message", |html| {
                for (i, x) in WALL_DEATH_MESSAGES.iter().enumerate() {
                    html.p_text("", x);
                    let chars = possible_endings.chars();
                    let chars = chars.skip(i).step_by(WALL_DEATH_MESSAGES.len());
                    for c in chars {
                        css.push_str(&format!(
                            ".die-message-wall:is(html:has(meta:last-of-type[content^='{1}' i]) .die-message-wall) > p:nth-child({0}) {{
                                display: block;
                            }}
                        ",
                            i + 1, c
                        ));
                    }
                }
                html.p("", |html| {
                    html.a("", "", "restart");
                    html.buf().push_str("<span>hover to see final position</span>");
                });
            });
            html.div("die-message-self die-message", |html| {
                for (i, x) in SELFCEST_DEATH_MESSAGES.iter().enumerate() {
                    html.p_text("", x);
                    let chars = possible_endings.chars();
                    let chars = chars.skip(i).step_by(WALL_DEATH_MESSAGES.len());
                    for c in chars {
                        css.push_str(&format!(
                            ".die-message-self:is(html:has(meta:last-of-type[content^='{1}' i]) .die-message-self) > p:nth-child({0}) {{
                                display: block;
                            }}
                        ",
                            i + 1, c
                        ));
                    }
                }
                html.p("", |html| {
                    html.a("", "", "restart");
                    html.buf().push_str("<span>hover to see final position</span>");
                });
            });
        });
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
                                    max-height: 100000vh;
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
