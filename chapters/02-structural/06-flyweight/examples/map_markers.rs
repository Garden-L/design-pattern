//! 강의용 실무 예제: 지도 마커 10만 개가 아이콘 3종을 공유한다.
//! 실행: cargo run -p flyweight --example flyweight-example
use std::collections::HashMap;
use std::rc::Rc;

/// 공유 상태: 크고 바뀌지 않는다.
struct Icon {
    name: &'static str,
    pixels: Vec<u8>,
}
/// 고유 상태: 마커마다 다르다.
struct Marker {
    x: u32,
    y: u32,
    icon: Rc<Icon>,
}

#[derive(Default)]
struct IconCache(HashMap<&'static str, Rc<Icon>>);
impl IconCache {
    fn get(&mut self, name: &'static str) -> Rc<Icon> {
        Rc::clone(self.0.entry(name).or_insert_with(|| {
            Rc::new(Icon {
                name,
                pixels: vec![0; 64 * 1024],
            })
        }))
    }
}

fn main() {
    let mut cache = IconCache::default();
    let names = ["cafe", "bank", "park"];
    let markers: Vec<Marker> = (0..100_000u32)
        .map(|i| Marker {
            x: i % 1_000,
            y: i / 1_000,
            icon: cache.get(names[i as usize % 3]),
        })
        .collect();

    let shared: usize = cache.0.values().map(|icon| icon.pixels.len()).sum();
    let copied: usize = markers.iter().map(|marker| marker.icon.pixels.len()).sum();
    let last = &markers[markers.len() - 1];
    println!("마커 {}개, 아이콘 {}종", markers.len(), cache.0.len());
    println!("마지막 마커: ({}, {}) {}", last.x, last.y, last.icon.name);
    println!(
        "공유할 때 {} KB, 복사했다면 {} MB",
        shared / 1024,
        copied / 1024 / 1024
    );
    assert_eq!(cache.0.len(), 3);
}
