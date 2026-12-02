use std::fs::File;
use std::sync::Arc;
use crush::soc::Id;
use pathfinder::diff_solver::post_processing_v5::write_unique_paths_to_file;

fn main() {

    //Test Example
    {
        let example_bdd = crush::bdd!(8;0;
            [
            ("L0",[(1;2,3)]);
            ("L1",[(2;4,5);(3;6,7)]);
            ("L2",[(4;8,0);(5;8,10);(6;9,10);(7;10,11)]);
            ("L3",[(8;0,13);(9;12,14);(10;14,0);(11;14,15)]);
            ("L4",[(12;16,0);(13;17,16);(14;17,0);(15;0,18)]);
            ("L5",[(16;19,0);(17;19,20);(18;20,0)]);
            ("L6",[(19;21,0);(20;0,21)]);
            ("",[(21;0,0)])
            ]);

        let mut file = File::create("test_paths.txt").expect("Could not create test file");
        write_unique_paths_to_file(Arc::new(example_bdd), 2, 5, &mut file);
    }
}