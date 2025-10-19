// Import specific items from the `minifb` crate. Curly-brace imports
// are like `use` in other languages: they bring the named symbols
// into the current namespace so you can reference `Key`, `Window`,
// and `WindowOptions` without the `minifb::` prefix.
use minifb::{Key, Window, WindowOptions};

// Import a standard library function to read a whole file into a
// String. `read_to_string` returns a `Result<String, std::io::Error>`
// which this code handles with `.expect(...)` below.
use std::fs::read_to_string;


// Constants for the window size. `usize` is the pointer-sized unsigned
// integer type used for indexing and sizes in Rust.
const WIDTH: usize = 320;
const HEIGHT: usize = 240;

// Size of each tile in pixels. MAP_WIDTH and MAP_HEIGHT are computed
// at compile time from WIDTH/HEIGHT divided by TILE_SIZE.
const TILE_SIZE: usize = 16;
const MAP_WIDTH: usize = WIDTH / TILE_SIZE;
const MAP_HEIGHT: usize = HEIGHT / TILE_SIZE;

// Define a simple `Player` struct with `x` and `y` tile coordinates.
// `struct` in Rust is similar to structs in C/C++ or classes without
// methods in other languages.
struct Player {
    x: usize,
    y: usize,
}

// `impl` blocks attach methods to a type. Here we implement methods
// for the `Player` struct.
impl Player {
    // Associated function `new` acts like a constructor. It returns
    // `Self`, which is an alias for the type the impl block is for
    // (here `Player`). The signature `-> Self` means this function
    // returns a `Player` value.
    fn new(x: usize, y: usize) -> Self  {
        Self { x, y}
    }

    // `update` takes `&mut self` (a mutable reference to the
    // instance) so it can change `self.x` and `self.y`. The second
    // parameter `window: &Window` is a shared (immutable) reference
    // to a `Window` provided by `minifb`.
    fn update(&mut self, window: &Window, map: &Vec<Vec<char>>) {
        // Check if arrow keys are pressed and move the player.
        // `saturating_sub` prevents underflow when subtracting from
        // an unsigned integer (it clamps at 0).
        // Replaced with collision detection against walls in the map
        if window.is_key_down(Key::Left) {
            let new_x = self.x.saturating_sub(1);
            if map[self.y][new_x] != '#' {
                self.x = new_x;
            }
        }
        if window.is_key_down(Key::Right) {
            let new_x = (self.x + 1).min(map[0].len() - 1);
            if map[self.y][new_x] != '#' {
                self.x = new_x;
            }
        }
        if window.is_key_down(Key::Up) {
            let new_y = self.y.saturating_sub(1);
            if map[new_y][self.x] != '#' {
                self.y = new_y;
            }
        }
        if window.is_key_down(Key::Down) {
            let new_y = (self.y + 1).min(map.len() - 1);
            if map[new_y][self.x] != '#' {
                self.y = new_y;
            }
        }
    }
}

fn main() {
    // Read the entire `map.txt` into a String. `expect` will panic
    // (crash) with the given message if reading fails. This is a
    // common quick way to handle `Result` when you want the program
    // to stop on error instead of handling it gracefully.
    let map_string = read_to_string("map.txt").expect("Failed to read map file");

    // Convert the multiline string into a 2D Vec of characters:
    // - `lines()` returns an iterator over the lines (borrowed slices)
    // - `map(|line| line.chars().collect())` converts each line into
    //   an iterator of `char` and collects that into a `Vec<char>`
    // - the outer `collect()` gathers all rows into a `Vec<Vec<char>>`.
    // The explicit type annotation `: Vec<Vec<char>>` is optional but
    // makes the intent clear to beginners.
    let map: Vec<Vec<char>> = map_string.lines().map(|line| line.chars().collect()).collect();

    // Create a pixel buffer initialized to zero (black). `vec![0;
    // WIDTH * HEIGHT]` creates a Vec<u32> containing WIDTH*HEIGHT
    // zeros. `u32` is used for pixel color values in `minifb`.
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    // Create a window. `Window::new(...)` returns a `Result<Window,
    // _>`; `expect(...)` either unwraps the `Window` or panics with
    // the message. `WindowOptions::default()` supplies default
    // window settings.
    let mut window = Window::new("Mythic Core", WIDTH, HEIGHT, WindowOptions::default()).expect("Failed to create window");

    // Initial position of the player (tile coordinates).
    let mut player = Player::new(1, 1);

    // Main loop: runs while the window is open and Escape is not
    // pressed. `&&` is logical AND. `window.is_open()` checks the
    // OS window state and `window.is_key_down(Key::Escape)` returns
    // true if the Escape key is down.
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Clear the buffer to black: iterate mutable references to
        // each pixel and set them to 0x000000. `iter_mut()` yields
        // `&mut u32` so we assign through the dereference `*pixel`.
        for pixel in buffer.iter_mut() {
            *pixel = 0x000000;
        }

        // Draw the map: iterate rows with `enumerate()` to get the
        // (y, row) index pair. `map.iter()` borrows the map; it
        // doesn't take ownership, so `map` can be used after this.
        for (y, row) in map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                // `match` is an expression that selects a value based
                // on `tile`. It's similar to `switch` in other
                // languages but more powerful and exhaustive.
                let color = match tile {
                    '#' => 0x444444, // wall color
                    '.' => 0x222222, // floor color
                    _ => 0x000000,   // default (fallback) color
                };

                // Fill the TILE_SIZE x TILE_SIZE area for this tile
                for dy in 0..TILE_SIZE {
                    for dx in 0..TILE_SIZE {
                        let px = x * TILE_SIZE + dx;
                        let py = y * TILE_SIZE + dy;
                        if px < WIDTH && py < HEIGHT {
                            buffer[py * WIDTH + px] = color;
                        }
                    }
                }
            }
        }

        // Draw the player as a white square at the player's tile
        // position. Similar nested loops fill the tile area.
        for dy in 0..TILE_SIZE {
            for dx in 0..TILE_SIZE {
                let px = player.x * TILE_SIZE + dx;
                let py = player.y * TILE_SIZE + dy;
                if px < WIDTH && py < HEIGHT {
                    buffer[py * WIDTH + px] = 0xFFFFFF; // white
                }
            }
        }

        // Update player position based on input. We pass a shared
        // reference to the window (`&window`) but the method takes
        // `&Window` so we borrow it. In the method signature we used
        // `&mut self` so `player` must be mutable (declared with
        // `let mut player`).
        player.update(&window, &map);

        // Send the buffer to the window. Again `expect` unwraps the
        // Result or panics with the message if something goes wrong.
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).expect("Failed to update window");
    }

    // Print out some diagnostics about the loaded map and the
    // expected map size based on constants. `println!` is a macro
    // (notice the trailing `!`) for printing to stdout.
    println!("Map size: {} x {}", map[0].len(), map.len());
    println!("Expected: {} x {}", MAP_WIDTH, MAP_HEIGHT);

}