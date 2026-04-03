use std::path::{Path, PathBuf};

pub struct Resource {
    pub path: String,
}
impl Resource {
    pub fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let path = path.strip_prefix("res").unwrap_or(path);
        Self {
            path: path.to_str().unwrap().into(),
        }
    }
    pub fn repr(&self) -> String {
        format!("@{}", self.path)
    }
}

// pub fn get_resource_path(kind: ResouceKind, name: &str) -> PathBuf {
//     let (folder, file_name) = match kind {
//         ResouceKind::Icon => ("icons", format!("{name}-9.png")),
//         ResouceKind::Img => ("img", format!("{name}")),
//         ResouceKind::Audio => ("audio", format!("{name}")),
//         ResouceKind::Advert => ("ads", format!("{name}")),
//     };
//     Path::new(&format!("res/{folder}/{file_name}")).into()
// }

// fn parse_resouce(res: &str) -> (ResouceKind, &str) {
//     let (kind, name) = res
//         .split_once(":")
//         .expect(&format!("invalid resouce format '{res}'"));
//     let kind = match kind {
//         "icon" => ResouceKind::Icon,
//         "audio" => ResouceKind::Audio,
//         "img" => ResouceKind::Img,
//         "ad" => ResouceKind::Advert,
//         _ => panic!("invalid resource type '{kind}'"),
//     };
//     (kind, name)
// }

fn resolve_for(string: &mut String, search: &str, resolver: &mut impl FnMut(&str) -> String) {
    let mut i = 0;
    assert!(search.ends_with("@"));
    loop {
        match string[i..].find(search) {
            Some(index) => {
                i += index + search.len();
                // dbg!(&string[i..i + 100]);
                let string_slice = &string[i..];
                let end = string_slice.find("\"").expect("unclosed quote");
                // let resource = dbg!(parse_resouce(dbg!(&string_slice[..end])));
                // let resource = parse_resouce(&string_slice[..end]);
                let resource = &string_slice[..end];
                //                      vvv -1 because of the @
                string.replace_range((i - 1)..(i + end), &resolver(resource));
                i += end;
            }
            None => break,
        }
    }
}

pub fn resolve_resources(
    (html, css): (&str, &str),
    // opt: ResolveOptions,
    mut resolver: impl FnMut(&str) -> String,
) -> (String, String) {
    let (mut html, mut css) = (html.to_owned(), css.to_owned());
    resolve_for(&mut html, "src=\"@", &mut resolver);
    resolve_for(&mut css, "url(\"@", &mut resolver);
    (html, css)
}
