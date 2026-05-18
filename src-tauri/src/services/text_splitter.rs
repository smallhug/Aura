const MAX_CHUNK_SIZE: usize = 900;

pub fn split_text(text: &str) -> Vec<String> {
    if text.len() <= MAX_CHUNK_SIZE {
        return vec![text.to_string()];
    }

    let mut chunks = Vec::new();
    let mut current_chunk = String::new();

    for paragraph in text.split('\n') {
        let paragraph_with_newline = if paragraph.is_empty() {
            "\n".to_string()
        } else {
            format!("{}\n", paragraph)
        };

        if current_chunk.len() + paragraph_with_newline.len() > MAX_CHUNK_SIZE {
            if !current_chunk.is_empty() {
                chunks.push(current_chunk.trim_end().to_string());
                current_chunk = String::new();
            }

            if paragraph_with_newline.len() > MAX_CHUNK_SIZE {
                for sentence in split_by_sentence(&paragraph_with_newline) {
                    if current_chunk.len() + sentence.len() > MAX_CHUNK_SIZE {
                        if !current_chunk.is_empty() {
                            chunks.push(current_chunk.trim_end().to_string());
                            current_chunk = String::new();
                        }
                    }
                    current_chunk.push_str(&sentence);
                }
            } else {
                current_chunk.push_str(&paragraph_with_newline);
            }
        } else {
            current_chunk.push_str(&paragraph_with_newline);
        }
    }

    if !current_chunk.is_empty() {
        chunks.push(current_chunk.trim_end().to_string());
    }

    chunks
}

fn split_by_sentence(text: &str) -> Vec<String> {
    let sentence_endings = ['.', '!', '?', '。', '！', '？', '\n'];
    let mut sentences = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        current.push(ch);
        if sentence_endings.contains(&ch) {
            sentences.push(current.clone());
            current.clear();
        }
    }

    if !current.is_empty() {
        sentences.push(current);
    }

    sentences
}

pub fn merge_translations(translations: &[String]) -> String {
    translations.join("\n")
}
