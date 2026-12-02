//!Implementation of Serpent cipher

use super::super::sbox::Sbox;
use super::{Cipher, CipherStructure};
use super::PropertyType;

/************************************************************
                        SERPENT
************************************************************/

fn to_words(input: u128) -> [u32; 4] {
    let mut words = [0u32; 4];
    for i in 0..32{
        for j in 0..4{
            let bit = (input >> (i*4+j)) & 1;
            words[j] |= (bit as u32) << (i)
        }
    }
    words
}

fn from_words(words: [u32; 4]) -> u128 {
    let mut output = 0u128;
    for i in 0..32{
        for j in 0..4{
            let bit = (words[j] >> i) & 1;
            output |= (bit as u128) << (i*4+j);
        }
    }
    output
}

#[derive(Clone)]
pub struct Serpent{
    size: usize,
    key_size: usize,
    sboxes:[Sbox;8],
}


impl Serpent {
    //Create a new instance of the cipher
    pub fn new() -> Serpent {
        let sboxes = [
            Sbox::new(4,4, vec![3, 8, 15, 1, 10, 6, 5, 11, 14, 13, 4, 2, 7, 0, 9, 12]),
            Sbox::new(4,4, vec![15, 12, 2, 7, 9, 0, 5, 10, 1, 11, 14, 8, 6, 13, 3, 4]),
            Sbox::new(4,4, vec![8, 6, 7, 9, 3, 12, 10, 15, 13, 1, 14, 4, 0, 11, 5, 2]),
            Sbox::new(4,4, vec![0, 15, 11, 8, 12, 9, 6, 3, 13, 1, 2, 4, 10, 7, 5, 14]),
            Sbox::new(4,4, vec![1, 15, 8, 3, 12, 0, 11, 6, 2, 5, 4, 10, 9, 14, 7, 13]),
            Sbox::new(4,4, vec![15, 5, 2, 11, 4, 10, 9, 12, 0, 3, 14, 8, 13, 6, 7, 1]),
            Sbox::new(4,4, vec![7, 2, 12, 5, 8, 4, 6, 11, 14, 9, 1, 15, 13, 3, 10, 0]),
            Sbox::new(4,4, vec![1, 13, 15, 0, 14, 8, 2, 11, 7, 4, 12, 10, 9, 3, 5, 6]),
        ];
        Serpent{
            size: 128,
            key_size: 256,
            sboxes,
        }
        }
}

impl Cipher for Serpent {
    fn structure(&self) -> CipherStructure {
        CipherStructure::Spn
    }
    fn size(&self) -> usize {
        self.size
    }
    fn key_size(&self) -> usize {
        self.key_size
    }
    fn num_sboxes(&self) -> usize {
        self.size / self.sbox(0).size_in()
    }
    fn sbox(&self, i: usize) -> &Sbox {
        &self.sboxes[(i/32)%8]
    }
    fn sbox_pos_in(&self, i: usize) -> usize {
        i*self.sbox(i).size_in()
    }
    fn sbox_pos_out(&self, i: usize) -> usize {
        i*self.sbox(i).size_out()
    }

    fn linear_layer(&self, input: u128) -> u128 {
        let w = to_words(input);
        let (mut x0, mut x1, mut x2, mut x3) = (w[0], w[1], w[2], w[3]);
        
        x0 = x0.rotate_left(13);
        x2 = x2.rotate_left(3);
        x1 ^= x0 ^ x2;
        x3 ^= x2 ^ (x0 << 3);
        x1 = x1.rotate_left(1);
        x3 = x3.rotate_left(7);
        x0 ^= x1 ^ x3;
        x2 ^= x3 ^ (x1 << 7);
        x0 = x0.rotate_left(5);
        x2 = x2.rotate_left(22);
        from_words([x0, x1, x2, x3])
    }

    fn linear_layer_inv(&self, input: u128) -> u128 {
        let w = to_words(input);
        let (mut x0, mut x1, mut x2, mut x3) = (w[0], w[1], w[2], w[3]);
        x2 = x2.rotate_right(22);
        x0 = x0.rotate_right(5);
        x2 ^= x3 ^ (x1 << 7);
        x0 ^= x1 ^ x3;
        x3 = x3.rotate_right(7);
        x1 = x1.rotate_right(1);
        x3 ^= x2 ^ (x0 << 3);
        x1 ^= x0 ^ x2;
        x2 = x2.rotate_right(3);
        x0 = x0.rotate_right(13);

        from_words([x0, x1, x2, x3])
    }
    fn reflection_layer(&self, _input: u128) -> u128 {
        panic!("Not implemented for this type of cipher")
    }

    #[allow(unused_variables)]
    fn key_schedule(&self, rounds: usize, key: &[u8]) -> Vec<u128> {
        panic!("Not implemented for this type of cipher")
    }

    #[allow(unused_variables)]
    fn encrypt(&self, input: u128, _round_keys: &[u128]) -> u128 {
        panic!("Not implemented for this type of cipher")
    }

    #[allow(unused_variables)]
    fn decrypt(&self, input: u128, _round_keys: &[u128]) -> u128 {
        panic!("Not implemented for this type of cipher")
    }

    fn name(&self) -> String {
        String::from("Serpent")
    }

    fn sbox_mask_transform(
        &self,
        input: u128,
        output: u128,
        property_type: PropertyType,
    ) -> (u128, u128){
        (input, self.linear_layer(output))
    }

    #[inline(always)]
    fn whitening(&self) -> bool {
        true
    }
}

impl Default for Serpent {
    fn default() -> Self {
        Serpent::new()
    }
}

