pub fn next(menu: Vec<String>, index: usize) -> usize {
    if menu.is_empty() {
        return 0;
    }
    let len = menu.len();
    let mut steps = 0;
    let mut current = index;

    loop {
        current = (current + 1) % len;
        steps += 1;
        if menu[current] != "" || steps >= len {
            break;
        }
    }
    current
}

pub fn prev(menu: Vec<String>, index: usize) -> usize {
    if menu.is_empty() {
        return 0;
    }
    let len = menu.len();
    let mut steps = 0;
    let mut current = index;

    loop {
        current = if current == 0 { len - 1 } else { current - 1 };
        steps += 1;
        if menu[current] != "" || steps >= len {
            break;
        }
    }
    current
}