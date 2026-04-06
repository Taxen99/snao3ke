use crate::html;

#[derive(Debug)]
pub struct HtmlBuilder<'a> {
    buf: &'a mut String,
}
impl<'a> From<&'a mut String> for HtmlBuilder<'a> {
    fn from(buf: &'a mut String) -> Self {
        Self { buf }
    }
}
impl<'a> HtmlBuilder<'a> {
    pub fn buf(&mut self) -> &mut String {
        self.buf
    }
    pub fn div(&mut self, class: impl AsRef<str>, mut cb: impl FnMut(&mut HtmlBuilder)) {
        emit_div(self.buf, class.as_ref(), |buf| cb(&mut HtmlBuilder { buf }));
    }
    // pub fn marker_img(&mut self, count: usize) {
    //     for _ in 0..count {
    //         self.buf.push_str("<img>");
    //     }
    // }
    pub fn anchor_target(&mut self, target: impl AsRef<str>) {
        self.buf.push_str(&format!(
            r#"<a class="{0}" id="{0}" name="{0}"></a>"#,
            target.as_ref()
        ));
    }
    pub fn a(&mut self, class: impl AsRef<str>, href: impl AsRef<str>, content: impl AsRef<str>) {
        self.buf.push_str(&format!(
            r#"<a class="{}" href="{}">{}</a>"#,
            class.as_ref(),
            href.as_ref(),
            content.as_ref()
        ));
    }
    pub fn marker_hr(&mut self, count: usize) {
        for _ in 0..count {
            self.buf.push_str("<hr>");
        }
    }
    pub fn img(&mut self, class: impl AsRef<str>, src: impl AsRef<str>) {
        emit_img(&mut self.buf, class.as_ref(), src.as_ref());
    }
    pub fn img_safe_ao3(&mut self, class: impl AsRef<str>, src: impl AsRef<str>) {
        let class = class.as_ref();
        self.p(class, |html| {
            html.img(class, src.as_ref());
        });
    }
    pub fn p(&mut self, class: impl AsRef<str>, mut cb: impl FnMut(&mut HtmlBuilder)) {
        emit_el(self.buf, "p", class.as_ref(), |buf| {
            cb(&mut HtmlBuilder { buf })
        });
    }
    pub fn p_text(&mut self, class: impl AsRef<str>, text: impl AsRef<str>) {
        // emit_el(&mut self.buf, "p", class.as_ref(), |buf| {
        //     buf.push_str(text.as_ref());
        // });
        emit_p(self.buf, class.as_ref(), text.as_ref());
    }
}

fn emit_div(s: &mut String, class: &str, mut cb: impl FnMut(&mut String)) {
    if class.is_empty() {
        s.push_str(&format!(r##"<div>"##));
    } else {
        s.push_str(&format!(r##"<div class="{class}">"##));
    }
    cb(s);
    s.push_str(&format!(r##"</div>"##));
}
fn emit_el(s: &mut String, el: &str, class: &str, mut cb: impl FnMut(&mut String)) {
    s.push_str(&format!(r##"<{el} class="{class}">"##));
    cb(s);
    s.push_str(&format!(r##"</{el}>"##));
}
fn emit_p(s: &mut String, class: &str, content: &str) {
    if class.trim().is_empty() {
        s.push_str(&format!(r##"<p>{content}</p>"##));
    } else {
        s.push_str(&format!(r##"<p class="{class}">{content}</p>"##));
    }
}
fn emit_tiny_p(s: &mut String) {
    s.push_str("<p></p>");
}
fn emit_img(s: &mut String, class: &str, src: &str) {
    s.push_str(&format!(r##"<img class="{class}" src="{src}" />"##));
}
