use crate::{Error, Result};

#[derive(Debug)]
pub(super) struct Element {
    pub(super) name: String,
    pub(super) parent: Option<String>,
    pub(super) start: usize,
    pub(super) content_start: usize,
    pub(super) content_end: usize,
    pub(super) end: usize,
    pub(super) self_closing: bool,
}

pub(super) fn parse_xml(source: &str) -> Result<Vec<Element>> {
    let bytes = source.as_bytes();
    let mut cursor = 0usize;
    let mut stack: Vec<(String, usize, usize)> = Vec::new();
    let mut elements = Vec::new();
    while cursor < bytes.len() {
        let Some(relative) = source[cursor..].find('<') else {
            break;
        };
        let start = cursor + relative;
        if source[start..].starts_with("<!--") {
            cursor = find_after(source, start + 4, "-->")?;
            continue;
        }
        if source[start..].starts_with("<![CDATA[") {
            cursor = find_after(source, start + 9, "]]>")?;
            continue;
        }
        if source[start..].starts_with("<?") {
            cursor = find_after(source, start + 2, "?>")?;
            continue;
        }
        if source[start..].starts_with("<!") {
            cursor = find_after(source, start + 2, ">")?;
            continue;
        }
        let end = tag_end(source, start + 1)?;
        let inner = source[start + 1..end].trim();
        if let Some(closing) = inner.strip_prefix('/') {
            let name = local_name(closing.trim());
            let (open_name, open_start, content_start) = stack
                .pop()
                .ok_or_else(|| Error::Invalid(format!("XML 存在多余的 </{name}>")))?;
            if name != open_name {
                return Err(Error::Invalid(format!(
                    "XML 标签不匹配：<{open_name}> 与 </{name}>"
                )));
            }
            let parent = stack.last().map(|item| item.0.clone());
            elements.push(Element {
                name,
                parent,
                start: open_start,
                content_start,
                content_end: start,
                end: end + 1,
                self_closing: false,
            });
        } else {
            let self_closing = inner.ends_with('/');
            let body = inner.trim_end_matches('/').trim();
            let name = local_name(body);
            if name.is_empty() {
                return Err(Error::Invalid("XML 存在空标签".to_string()));
            }
            if self_closing {
                let parent = stack.last().map(|item| item.0.clone());
                elements.push(Element {
                    name,
                    parent,
                    start,
                    content_start: end + 1,
                    content_end: end + 1,
                    end: end + 1,
                    self_closing: true,
                });
            } else {
                stack.push((name, start, end + 1));
            }
        }
        cursor = end + 1;
    }
    if let Some((name, _, _)) = stack.last() {
        return Err(Error::Invalid(format!("XML 标签 <{name}> 未闭合")));
    }
    Ok(elements)
}

pub(super) fn local_name(value: &str) -> String {
    let name = value
        .split(|character: char| character.is_whitespace() || character == '/' || character == '>')
        .next()
        .unwrap_or("");
    name.rsplit(':').next().unwrap_or(name).to_string()
}

pub(super) fn tag_end(source: &str, mut cursor: usize) -> Result<usize> {
    let bytes = source.as_bytes();
    let mut quote = None;
    while cursor < bytes.len() {
        let character = bytes[cursor] as char;
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if character == '>' && quote.is_none() {
            return Ok(cursor);
        }
        cursor += 1;
    }
    Err(Error::Invalid("XML 标签缺少 >".to_string()))
}

pub(super) fn find_after(source: &str, start: usize, needle: &str) -> Result<usize> {
    source[start..]
        .find(needle)
        .map(|index| start + index + needle.len())
        .ok_or_else(|| Error::Invalid(format!("XML 缺少 {needle}")))
}

pub(super) fn expand_self_closing_settings(xml: &str) -> Result<Option<String>> {
    let elements = parse_xml(xml)?;
    let root = root_settings(&elements)?;
    if !root.self_closing {
        return Ok(None);
    }
    let tag = &xml[root.start..root.end];
    let slash = tag
        .rfind('/')
        .ok_or_else(|| Error::Invalid("无效 settings 根元素".to_string()))?;
    let qualified_name = tag
        .trim_start_matches('<')
        .split(|character: char| character.is_whitespace() || character == '/' || character == '>')
        .next()
        .unwrap_or("settings");
    let expanded = format!("{}></{qualified_name}>", &tag[..slash]);
    Ok(Some(replace_range(xml, root.start, root.end, &expanded)))
}

pub(super) fn root_settings(elements: &[Element]) -> Result<&Element> {
    elements
        .iter()
        .find(|element| element.name == "settings" && element.parent.is_none())
        .ok_or_else(|| Error::Invalid("settings.xml 缺少根 settings 元素".to_string()))
}

pub(super) fn direct_children<'a>(
    elements: &'a [Element],
    parent: &Element,
    name: &str,
) -> Vec<&'a Element> {
    elements
        .iter()
        .filter(|element| {
            element.name == name
                && element.start >= parent.content_start
                && element.end <= parent.content_end
                && element.parent.as_deref() == Some(parent.name.as_str())
        })
        .collect()
}

pub(super) fn direct_child<'a>(
    elements: &'a [Element],
    parent: &Element,
    name: &str,
) -> Option<&'a Element> {
    direct_children(elements, parent, name).into_iter().next()
}

pub(super) fn contained_in_settings(
    element: &Element,
    settings: &Element,
    elements: &[Element],
) -> bool {
    element.start >= settings.content_start
        && element.end <= settings.content_end
        && elements.iter().any(|parent| {
            parent.name == "mirrors"
                && parent.parent.as_deref() == Some("settings")
                && parent.start >= settings.content_start
                && parent.end <= settings.content_end
                && element.start >= parent.content_start
                && element.end <= parent.content_end
        })
}

pub(super) fn replace_range(source: &str, start: usize, end: usize, replacement: &str) -> String {
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(replacement);
    result.push_str(&source[end..]);
    result
}

pub(super) fn encode_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub(super) fn decode_xml_text(value: &str) -> Result<String> {
    if let Some(cdata) = value
        .strip_prefix("<![CDATA[")
        .and_then(|text| text.strip_suffix("]]>"))
    {
        return Ok(cdata.to_string());
    }
    decode_xml(value)
}

pub(super) fn decode_xml(value: &str) -> Result<String> {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(index) = rest.find('&') {
        output.push_str(&rest[..index]);
        let end = rest[index..]
            .find(';')
            .map(|offset| index + offset)
            .ok_or_else(|| Error::Invalid("XML 实体缺少分号".to_string()))?;
        let entity = &rest[index + 1..end];
        let decoded = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            value if value.starts_with("#x") => char::from_u32(
                u32::from_str_radix(&value[2..], 16)
                    .map_err(|_| Error::Invalid("无效 XML 实体".to_string()))?,
            )
            .ok_or_else(|| Error::Invalid("无效 XML 码点".to_string()))?,
            value if value.starts_with('#') => char::from_u32(
                value[1..]
                    .parse()
                    .map_err(|_| Error::Invalid("无效 XML 实体".to_string()))?,
            )
            .ok_or_else(|| Error::Invalid("无效 XML 码点".to_string()))?,
            _ => return Err(Error::Invalid(format!("不支持的 XML 实体 &{entity};"))),
        };
        output.push(decoded);
        rest = &rest[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
}
