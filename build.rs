// SPDX-License-Identifier: LGPL-2.1-or-later
// Copyright (C) 2026 TheGreat999

//! Renders icons/warp-tray-{connected,disconnected}.svg at several sizes and embeds the
//! pixels in the binary, so the tray icon never depends on the desktop's icon-theme lookup.
//! Edit an SVG, rebuild (./install.sh), done.

use std::{env, fs, path::PathBuf};

use resvg::{tiny_skia, usvg};

const STATES: [&str; 2] = ["connected", "disconnected"];
const SIZES: [u32; 9] = [16, 22, 24, 32, 44, 48, 64, 96, 128];

fn main() {
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut rs = String::new();

    for state in STATES {
        let svg_path = format!("icons/warp-tray-{state}.svg");
        let data = fs::read(&svg_path).unwrap_or_else(|e| {
            panic!("cannot read {svg_path}: {e}\nPut both SVGs in icons/ (warp-tray-connected.svg, warp-tray-disconnected.svg).")
        });
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default())
            .unwrap_or_else(|e| panic!("cannot parse {svg_path}: {e}"));
        let svg_size = tree.size();

        rs.push_str(&format!(
            "pub static {}: &[(i32, &[u8])] = &[\n",
            state.to_uppercase()
        ));
        for size in SIZES {
            let mut pixmap = tiny_skia::Pixmap::new(size, size).unwrap();
            let transform = tiny_skia::Transform::from_scale(
                size as f32 / svg_size.width(),
                size as f32 / svg_size.height(),
            );
            resvg::render(&tree, transform, &mut pixmap.as_mut());

            // tiny-skia is premultiplied RGBA; the tray wants straight-alpha ARGB32.
            let mut argb = Vec::with_capacity((size * size * 4) as usize);
            for px in pixmap.pixels() {
                let c = px.demultiply();
                argb.extend_from_slice(&[c.alpha(), c.red(), c.green(), c.blue()]);
            }

            let file = out_dir.join(format!("{state}_{size}.argb"));
            fs::write(&file, &argb).unwrap();
            rs.push_str(&format!(
                "    ({size}, include_bytes!({:?})),\n",
                file.to_str().unwrap()
            ));
        }
        rs.push_str("];\n");
    }

    fs::write(out_dir.join("icons.rs"), rs).unwrap();
}
