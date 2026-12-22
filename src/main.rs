fn main() { 
    // println!("Hai   ");
    // println!("Hello Rust");
    // print!("Nama: Dzaky Rafif Ariza\n");
    // println!("NIM: 109062500122");
    // print!("Hidup Joko\nwi");
    // **basic output**

    // let name = "Dzaky Rafif Ariza";
    // let mut nim = "109062500122";
    // let prodi = "Sistem Informasi";
    // let mut fakultas = "Fakultas Rekayasa Industri";
    // let mut perguruantinggi = "Universitas Telkom Purwokerto";
    // let mut x = 30;

    // print!("{} adalah seorang mahasiswa di {} dengan prodi {} \n
    //         dan NIM: {} yang sedang menjalani masa perkuliahan pada semester 3.\n
    //         Prodi {} itu sendiri berada di bawah naungan Fakultas {} dengan umur {}", name, perguruantinggi, prodi, nim, prodi, fakultas, x);

    // x = 20;
    // nim = "25006001222";
    // fakultas = "Fakultas Ilmu Komputer";
    // perguruantinggi = "Universitas Brawijaya";

    //  print!("{} adalah seorang mahasiswa di {} dengan prodi {} \n
    //         dan NIM: {} yang sedang menjalani masa perkuliahan pada semester 3.\n
    //         Prodi {} itu sendiri berada di bawah naungan Fakultas {} dengan umur {}", name, perguruantinggi, prodi, nim, prodi, fakultas, x);


    // let mut x = 5;
    // println!("Before: {}", x);  
    // x = 10;
    // // println!("After: {}", x);
    // let player_name = "Iza";
    // let mut health = 100;
    // let mut stats = 0;
    // let mut level = 1;

    // health -= 40;
    // stats += 400;
    // level += 3;

    // print!("===Pertandingan Selesai====\n");
    // print!("{} berhasil memenangkan pertandingan.\nDengan hasil {}, dan berhak naik level menjadi level {}\n", player_name, stats, level);
    // print!("Cek status health bar: {}", health);

    // Belajar rust - variael - output -syntax
    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // Tipe data di rust
    // let temperature: i32 = -5;
    // let age: u32 = 32;

    // print!("Temperature: {}\n", temperature);
    // print!("Age: {}\n", age);
    // catatan
    /* i disini berfungsi untuk menyimpan angka yang berada di rentang kiri (negatif) dan juga rentang kanan (positif)
    , sedangkan u digunakan untuk menyimpan angka positif yakni dari 0 hingga 255(tergantung jumlah angka dibelakang simbol u)
    */
    // let kembalian: f32 = 20000.35999;

    // print!("kembalian belanja doni adalah {}", kembalian);
    /* floating point, adalah fungsi pembulatan yang dimiliki rust untuk menyimpan angka desimal yang memiliki nilai koreksi
    contohnya, f64 untuk tingkat ketelitian sebanyak 15 digit dibelakang koma, sedangkan f32 untuk 7 digit */

    // let nilai_ku: char = 'B';
    // println!("Nilai ku adalah {}", nilai_ku);

    // let name: &str = "Johan";
    // println!("My name is {} and my grade is {}", name, nilai_ku);

    // let login: bool = true;
    // print!("Apakah user sudah login? {}", login);

    // Belajar rust - tipe data -> hari ke 3
    
    // ini hanya bahan belajar, jangan diambil hati.
    // tapi kalau mau didoain kesana ya boleh

    // const LAHIR: i32 = 21;
    // const NAMABELAKANG: &str = "Ariza";

    // print!("Hi mr. {} who's born on {} February", NAMABELAKANG, LAHIR * 2);
    //untuk const nama variabel ditulis dengan UPPERCASE dan juga harus memiliki tipe data

    // checkpoint const

    // let harga: i32 = 3000;
    // let barang: i32 = 421;

    // println!("Barang yang kamu beli sejumlah {} dengan harga jual perproduk adalah {}", harga, barang);
    // let harga_total = harga as f64 / barang as f64;
    // println!("Biaya yang perlu dikeluarkan adalah sebesar Rp{}", harga_total);

    // type casting dalam rust tidak diputuskan secara otomatis oleh rust, melainkan secara manual
    // ada decimal ke bilangan bulat (integers)
    // let decimal: f64 = 223.44599111;
    // let integers = decimal as i64;
    // print!("{}", integers);

    // diantara dua tipe integer
    // let sigma: u16 = 300;
    // let alpha = sigma as i32;

    // let gamma: i32 = 300;
    // let zeta = gamma as u8;
    // print!("{}", zeta);

    // dari kalimat menjadi integer
    // let text = "19";
    // let umur: i32 = text.parse().unwrap();

    // let number: i32 = 27;
    // let umur = number.to_string();
    // print!("{}", umur);
    /* jadi dalam rust itu ada type casting, dari angka ke huruf maupun sebaliknya atau diantara dua tipe bilangan
    untuk fungsi yang digunakan dari number ke string itu pake .to_string() sedangkan dari string ke number itu pake fungsi .parse().unwrap()*/
    
    // checkpoint type casting
    // operator
    /*
    Math operator = +, -, *, /, %
    Comparison operator = >, <, >=, !=, ==
    Logical = &&, ||, ! (and, or, not)
    */
    // let mut x = 10;
    // println!("Start: {}", x);

    //  x += 5;
    // println!("After += 5: {}", x);

    //  x -= 2;
    // println!("After -= 2: {}", x);

    //  x *= 2;
    //  println!("After *= 2: {}", x);

    //  x /= 3;
    // println!("After /= 3: {}", x as f64);

    // x %= 4;
    // println!("After %= 4: {}", x);

//     let logged_in = true;
//   let is_admin = false;

//   println!("Is regular user: {}", logged_in && !is_admin);
//   println!("Has any access: {}", logged_in || is_admin);
//   println!("Not logged in: {}", !logged_in);
}
