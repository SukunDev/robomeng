//! Yang ada di sekitar pet: jendela dan bar. Semua ukuran dalam piksel sprite, diukur dari kiri
//! permukaan dan dari lantai.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jendela {
    pub id: u64,
    pub kiri: f64,
    pub lebar: f64,
    /// Ketinggian tepi atas dan tepi bawahnya dari lantai.
    pub atas: f64,
    pub bawah: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dunia {
    pub jendela: Vec<Jendela>,
    pub bar_kiri: bool,
    pub bar_kanan: bool,
    /// Ada aplikasi layar penuh; pet tidak akan terlihat di depannya.
    pub layar_penuh: bool,
}

impl Dunia {
    pub fn cari(&self, id: u64) -> Option<&Jendela> {
        self.jendela.iter().find(|j| j.id == id)
    }

    /// Apakah kotak selebar dan setinggi `sisi` di posisi ini tertutup jendela, walau sebagian.
    pub fn menutupi(&self, x: f64, naik: f64, sisi: (f64, f64)) -> bool {
        self.jendela.iter().any(|j| {
            j.kiri < x + sisi.0 && x < j.kiri + j.lebar && j.bawah < naik + sisi.1 && naik < j.atas
        })
    }
}
