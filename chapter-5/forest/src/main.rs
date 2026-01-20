// The forest module is defined in the crate root. 
// While forest isn’t public, because the tree_cover module is defined in the same module as forest
// (that is, tree_cover and forest are siblings), we can refer to forest from tree_cover.
// see https://devdocs.io/rust/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree
mod forest {
    pub(crate) fn enter_area(area: &str) {
        match area {
            "tree cover" => println!("It's getting darker..."),
            "witches coven" => println!("It's getting spookier..."),
            "walking path" => println!("It's getting easier to walk..."),
            x => panic!("Unexpected area: {}", x),
        }
    }
}

pub mod tree_cover {
    pub fn enter() {
        crate::forest::enter_area("tree cover");
    }
}

pub mod witches_coven {
    pub fn enter() {
        crate::forest::enter_area("witches coven");
    }
}

pub mod walking_path {
    pub fn enter() {
        crate::forest::enter_area("walking path");
    }
}
fn main() {
    walking_path::enter();
}
