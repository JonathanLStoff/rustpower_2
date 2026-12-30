use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const SECTOR_SIZE: usize = 128;

pub const TOTAL_SECTORS: usize = 2048;

pub const MAX_SECTOR: u32 = 2048;

pub const TOTAL_CAPACITY_BYTES: usize = TOTAL_SECTORS * SECTOR_SIZE;

pub const ACCESS_TIME: u32 = 5;

pub const DEFAULT_RBADDR: i32 = 2;

pub static REDFORTH_IMG: &[u8] = include_bytes!("redforth.img");

pub static REDFORTH_XP_IMG: &[u8] = include_bytes!("redforthxp.img");

pub fn read_system_image_sector(img: &[u8], sector: u32) -> [u8; SECTOR_SIZE] {
    let mut buf = [0u8; SECTOR_SIZE];
    let start = (sector as usize) * SECTOR_SIZE;
    if start < img.len() {
        let end = (start + SECTOR_SIZE).min(img.len());
        let count = end - start;
        buf[..count].copy_from_slice(&img[start..end]);
    }
    buf
}

fn sector_bytes(hex: &str) -> Option<Vec<u8>> {
    if hex.len() != SECTOR_SIZE * 2 || !hex.is_ascii() {
        return None;
    }
    (0..SECTOR_SIZE)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok())
        .collect()
}

pub fn generate_serial_number() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0x1234_5678_9ABC_DEF0);
    let mut rng = (seed ^ 0x5DEECE66D) as u64;
    let mut out = String::with_capacity(16);
    for _ in 0..16 {
        rng = rng.wrapping_mul(0x5DEECE66D).wrapping_add(0xB);
        let digit = ((rng >> 16) & 0xF) as u8;
        out.push(char::from_digit(digit as u32, 16).unwrap_or('0'));
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloppyDiskType {

    Blank,

    ForthBoot,

    ForthExtra,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiskKind {

    Blank,

    System(u8),
}

pub trait DiskStore {

    fn label(&self) -> Option<String>;

    fn set_label(&mut self, label: &str);

    fn serial(&mut self) -> Option<String>;

    fn read_sector(&mut self, sector: u32) -> Option<[u8; SECTOR_SIZE]>;

    fn write_sector(&mut self, sector: u32, data: &[u8; SECTOR_SIZE]) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FloppyDisk {
    pub disk_type: FloppyDiskType,
    pub label: Option<String>,
    pub serial: Option<String>,
    pub sectors: HashMap<u32, Vec<u8>>,
}

impl FloppyDisk {

    pub fn new_blank() -> Self {
        Self {
            disk_type: FloppyDiskType::Blank,
            label: None,
            serial: None,
            sectors: HashMap::new(),
        }
    }

    pub fn new_forth_boot() -> Self {
        Self {
            disk_type: FloppyDiskType::ForthBoot,
            label: Some("System Disk".into()),
            serial: Some("0000000000000001".into()),
            sectors: HashMap::new(),
        }
    }

    pub fn new_forth_extra() -> Self {
        Self {
            disk_type: FloppyDiskType::ForthExtra,
            label: Some("System Disk".into()),
            serial: Some("0000000000000002".into()),
            sectors: HashMap::new(),
        }
    }

    pub fn from_type(disk_type: FloppyDiskType) -> Self {
        match disk_type {
            FloppyDiskType::Blank => Self::new_blank(),
            FloppyDiskType::ForthBoot => Self::new_forth_boot(),
            FloppyDiskType::ForthExtra => Self::new_forth_extra(),
        }
    }

    pub fn from_item_id(item_id: &str) -> Option<Self> {
        match item_id {
            "rustpower_2:blank_disk" => Some(Self::new_blank()),
            "rustpower_2:forth_boot_disk" => Some(Self::new_forth_boot()),
            "rustpower_2:forth_extra_disk" => Some(Self::new_forth_extra()),
            _ => None,
        }
    }

    pub fn item_id(&self) -> &'static str {
        match self.disk_type {
            FloppyDiskType::Blank => "rustpower_2:blank_disk",
            FloppyDiskType::ForthBoot => "rustpower_2:forth_boot_disk",
            FloppyDiskType::ForthExtra => "rustpower_2:forth_extra_disk",
        }
    }

    pub fn meta(&self) -> u16 {
        match self.disk_type {
            FloppyDiskType::Blank => 0,
            FloppyDiskType::ForthBoot => 1,
            FloppyDiskType::ForthExtra => 2,
        }
    }

    pub fn rarity(&self) -> u8 {
        match self.disk_type {
            FloppyDiskType::Blank => 0,
            FloppyDiskType::ForthBoot | FloppyDiskType::ForthExtra => 1,
        }
    }

    pub fn unlocalized_name(&self) -> &'static str {
        match self.disk_type {
            FloppyDiskType::Blank => "item.disk",
            FloppyDiskType::ForthBoot => "item.disk.forth",
            FloppyDiskType::ForthExtra => "item.disk.forthxp",
        }
    }

    pub fn display_name(&self) -> String {
        if let Some(ref l) = self.label {
            if !l.is_empty() {
                return l.clone();
            }
        }
        match self.disk_type {
            FloppyDiskType::Blank => "Blank Floppy Disk".into(),
            FloppyDiskType::ForthBoot => "RedPower Forth Boot Disk".into(),
            FloppyDiskType::ForthExtra => "RedPower Forth Extra Disk".into(),
        }
    }

    pub fn save_nbt(&self, nbt: &mut HashMap<String, String>) {
        if self.disk_type != FloppyDiskType::Blank {
            return;
        }
        if let Some(label) = &self.label {
            nbt.insert("disk_label".into(), label.clone());
        }
        if let Some(serial) = &self.serial {
            nbt.insert("disk_serial".into(), serial.clone());
        }
        for (sector, bytes) in &self.sectors {
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            nbt.insert(format!("disk_{sector}"), hex);
        }
    }

    pub fn load_nbt(&mut self, nbt: &HashMap<String, String>) {
        if self.disk_type != FloppyDiskType::Blank {
            return;
        }
        self.label = nbt.get("disk_label").cloned();
        self.serial = nbt.get("disk_serial").cloned();
        self.sectors = nbt
            .iter()
            .filter_map(|(k, v)| {
                let sector = k.strip_prefix("disk_")?.parse().ok()?;
                Some((sector, sector_bytes(v)?))
            })
            .collect();
    }

    pub fn disk_kind(&self) -> DiskKind {
        match self.disk_type {
            FloppyDiskType::Blank => DiskKind::Blank,
            FloppyDiskType::ForthBoot => DiskKind::System(1),
            FloppyDiskType::ForthExtra => DiskKind::System(2),
        }
    }
}

impl DiskStore for FloppyDisk {
    fn label(&self) -> Option<String> {
        match self.disk_type {
            FloppyDiskType::Blank => self.label.clone(),
            FloppyDiskType::ForthBoot | FloppyDiskType::ForthExtra => Some("System Disk".into()),
        }
    }

    fn set_label(&mut self, label: &str) {
        if self.disk_type == FloppyDiskType::Blank {
            self.label = Some(label.to_string());
        }
    }

    fn serial(&mut self) -> Option<String> {
        match self.disk_type {
            FloppyDiskType::Blank => {
                if self.serial.is_none() {
                    self.serial = Some(generate_serial_number());
                }
                self.serial.clone()
            }
            FloppyDiskType::ForthBoot => Some("0000000000000001".into()),
            FloppyDiskType::ForthExtra => Some("0000000000000002".into()),
        }
    }

    fn read_sector(&mut self, sector: u32) -> Option<[u8; SECTOR_SIZE]> {
        if sector > MAX_SECTOR {
            return None;
        }
        match self.disk_type {
            FloppyDiskType::Blank => {
                let bytes = self
                    .sectors
                    .get(&sector)
                    .and_then(|v| {
                        let mut arr = [0u8; SECTOR_SIZE];
                        if v.len() == SECTOR_SIZE {
                            arr.copy_from_slice(v);
                            Some(arr)
                        } else {
                            None
                        }
                    })
                    .unwrap_or([0u8; SECTOR_SIZE]);
                Some(bytes)
            }
            FloppyDiskType::ForthBoot => Some(read_system_image_sector(REDFORTH_IMG, sector)),
            FloppyDiskType::ForthExtra => Some(read_system_image_sector(REDFORTH_XP_IMG, sector)),
        }
    }

    fn write_sector(&mut self, sector: u32, data: &[u8; SECTOR_SIZE]) -> bool {
        if sector > MAX_SECTOR {
            return false;
        }
        match self.disk_type {
            FloppyDiskType::Blank => {
                self.sectors.insert(sector, data.to_vec());
                true
            }
            FloppyDiskType::ForthBoot | FloppyDiskType::ForthExtra => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskDrive {

    pub rbaddr: i32,

    pub rotation: u8,

    pub has_disk: bool,

    pub active: bool,

    pub access_time: u32,

    pub sector: u32,

    pub cmdreg: i32,

    pub databuf: Vec<u8>,

    pub inserted_disk: Option<FloppyDisk>,
}

impl Default for DiskDrive {
    fn default() -> Self {
        Self::new()
    }
}

impl DiskDrive {

    pub fn new() -> Self {
        Self {
            rbaddr: DEFAULT_RBADDR,
            rotation: 0,
            has_disk: false,
            active: false,
            access_time: 0,
            sector: 0,
            cmdreg: 0,
            databuf: vec![0; SECTOR_SIZE],
            inserted_disk: None,
        }
    }

    pub fn insert_disk(&mut self, disk: FloppyDisk) -> bool {
        if self.has_disk || self.inserted_disk.is_some() {
            return false;
        }
        self.inserted_disk = Some(disk);
        self.has_disk = true;
        true
    }

    pub fn eject_disk(&mut self) -> Option<FloppyDisk> {
        if !self.has_disk || self.active {
            return None;
        }
        let disk = self.inserted_disk.take();
        self.has_disk = false;
        disk
    }

    pub fn save_nbt(&self, nbt: &mut HashMap<String, String>) {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        nbt.insert("rbaddr".into(), self.rbaddr.to_string());
        nbt.insert("act".into(), u8::from(self.active).to_string());
        nbt.insert("actime".into(), self.access_time.to_string());
        nbt.insert("sect".into(), self.sector.to_string());
        nbt.insert("cmd".into(), (self.cmdreg & 0xFF).to_string());
        nbt.insert("data".into(), hex(&self.databuf));
        nbt.retain(|k, _| !k.starts_with("disk"));
        let Some(disk) = &self.inserted_disk else {
            return;
        };
        nbt.insert("disk".into(), disk.item_id().into());
        disk.save_nbt(nbt);
    }

    pub fn from_nbt_map(nbt: &HashMap<String, String>) -> Self {
        fn number<T: std::str::FromStr>(nbt: &HashMap<String, String>, key: &str, or: T) -> T {
            nbt.get(key).and_then(|v| v.parse().ok()).unwrap_or(or)
        }
        let mut drive = Self::new();
        drive.rbaddr = number(nbt, "rbaddr", DEFAULT_RBADDR);
        drive.active = number(nbt, "act", 0u8) != 0;
        drive.access_time = number(nbt, "actime", 0);
        drive.sector = number(nbt, "sect", 0);
        drive.cmdreg = match number(nbt, "cmd", 0) {
            0xFF => -1,
            command => command,
        };
        if let Some(data) = nbt.get("data").and_then(|t| sector_bytes(t)) {
            drive.databuf = data;
        }
        if let Some(mut disk) = nbt.get("disk").and_then(|id| FloppyDisk::from_item_id(id)) {
            disk.load_nbt(nbt);
            drive.inserted_disk = Some(disk);
            drive.has_disk = true;
        }
        drive
    }

    pub fn rb_read(&self, reg: usize) -> u8 {
        if reg < SECTOR_SIZE {
            return self.databuf[reg];
        }
        match reg {
            128 => (self.sector & 0xFF) as u8,
            129 => (self.sector >> 8) as u8,
            130 => (self.cmdreg & 0xFF) as u8,
            131 => self.status_flags(),
            _ => 0,
        }
    }

    pub fn rb_write(&mut self, reg: usize, dat: u8) {
        if reg < SECTOR_SIZE {
            self.databuf[reg] = dat;
            return;
        }
        match reg {
            128 => self.sector = (self.sector & 0xFF00) | (dat as u32),
            129 => self.sector = (self.sector & 0x00FF) | ((dat as u32) << 8),
            130 => self.cmdreg = dat as i32,
            _ => {}
        }
    }

    pub fn status_flags(&self) -> u8 {
        let mut flags = 0u8;
        if self.has_disk || self.inserted_disk.is_some() {
            flags |= 0x01;
        }
        if self.active {
            flags |= 0x02;
        }
        flags
    }

    fn fill_str(&mut self, s: &str) {
        self.databuf.fill(0);
        let b = s.as_bytes();
        let n = b.len().min(SECTOR_SIZE);
        self.databuf[..n].copy_from_slice(&b[..n]);
    }

    pub fn tick_self(&mut self) -> bool {
        let mut changed = false;
        if self.cmdreg != 0 && self.cmdreg != -1 {
            if let Some(mut disk) = self.inserted_disk.take() {
                let kind = disk.disk_kind();
                self.run_cmd(&kind, &mut disk);
                self.inserted_disk = Some(disk);
                self.has_disk = true;
                self.access_time = ACCESS_TIME;
                if !self.active {
                    self.active = true;
                    changed = true;
                }
            } else {
                self.cmdreg = -1;
            }
        }
        if self.access_time > 0 {
            self.access_time -= 1;
            if self.access_time == 0 {
                self.active = false;
                changed = true;
            }
        }
        changed
    }

    pub fn tick(&mut self, disk: Option<(&DiskKind, &mut dyn DiskStore)>) -> bool {
        let mut changed = false;
        if self.cmdreg != 0 && self.cmdreg != -1 {
            match disk {
                None => self.cmdreg = -1,
                Some((kind, store)) => {
                    self.run_cmd(kind, store);
                    self.access_time = ACCESS_TIME;
                    if !self.active {
                        self.active = true;
                        changed = true;
                    }
                }
            }
        }
        if self.access_time > 0 {
            self.access_time -= 1;
            if self.access_time == 0 {
                self.active = false;
                changed = true;
            }
        }
        changed
    }

    fn run_cmd(&mut self, kind: &DiskKind, store: &mut dyn DiskStore) {
        let system = matches!(kind, DiskKind::System(_));
        match self.cmdreg {
            1 => {

                self.databuf.fill(0);
                if system {
                    self.fill_str("System Disk");
                } else if let Some(l) = store.label() {
                    self.fill_str(&l);
                }
                self.cmdreg = 0;
            }
            2 => {

                if system {
                    self.cmdreg = -1;
                } else {
                    let len = self
                        .databuf
                        .iter()
                        .take(64)
                        .take_while(|&&b| b != 0)
                        .count();
                    let label: String = self.databuf[..len]
                        .iter()
                        .map(|&b| (b & 0x7F) as char)
                        .collect();
                    store.set_label(&label);
                    self.cmdreg = 0;
                }
            }
            3 => {

                self.databuf.fill(0);
                if let DiskKind::System(n) = kind {
                    self.fill_str(&format!("{:016}", n));
                } else if let Some(s) = store.serial() {
                    self.fill_str(&s);
                }
                self.cmdreg = 0;
            }
            4 => {

                if self.sector > MAX_SECTOR {
                    self.cmdreg = -1;
                } else if let Some(d) = store.read_sector(self.sector) {
                    self.databuf.copy_from_slice(&d);
                    self.cmdreg = 0;
                } else {
                    self.cmdreg = -1;
                }
            }
            5 => {

                if system || self.sector > MAX_SECTOR {
                    self.cmdreg = -1;
                } else {
                    let mut d = [0u8; SECTOR_SIZE];
                    d.copy_from_slice(&self.databuf);
                    self.cmdreg = if store.write_sector(self.sector, &d) {
                        0
                    } else {
                        -1
                    };
                }
            }
            _ => self.cmdreg = -1,
        }
    }
}

pub fn on_item_use_first(disk: FloppyDisk, drive: &mut DiskDrive) -> bool {
    drive.insert_disk(disk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drive_default_placement_level1() {
        let drive = DiskDrive::new();
        assert_eq!(drive.rbaddr, 2);
        assert_eq!(drive.sector, 0);
        assert_eq!(drive.cmdreg, 0);
        assert_eq!(drive.databuf.len(), 128);
        assert!(!drive.has_disk);
        assert!(!drive.active);
        assert_eq!(drive.status_flags(), 0);
    }

    #[test]
    fn test_disk_insertion_and_ejection_level2() {
        let mut drive = DiskDrive::new();
        let disk = FloppyDisk::new_blank();

        assert!(drive.insert_disk(disk));
        assert!(drive.has_disk);
        assert_eq!(drive.status_flags() & 1, 1);

        let disk2 = FloppyDisk::new_blank();
        assert!(!drive.insert_disk(disk2));

        let ejected = drive.eject_disk();
        assert!(ejected.is_some());
        assert!(!drive.has_disk);
        assert_eq!(drive.status_flags() & 1, 0);

        assert!(drive.insert_disk(FloppyDisk::new_blank()));
        drive.rb_write(130, 3);
        drive.tick_self();
        assert!(drive.active);
        assert_eq!(drive.status_flags(), 3);
        assert!(drive.eject_disk().is_none());

        for _ in 0..ACCESS_TIME {
            drive.tick_self();
        }
        assert!(!drive.active);
        assert!(drive.eject_disk().is_some());
    }

    #[test]
    fn test_blank_disk_sector_read_write_level2() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_blank());

        drive.rb_write(0, 0xAB);
        drive.rb_write(1, 0xCD);
        drive.rb_write(127, 0xEF);

        drive.rb_write(128, 42);
        drive.rb_write(129, 0);

        drive.rb_write(130, 5);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);

        for i in 0..128 {
            drive.rb_write(i, 0);
        }
        assert_eq!(drive.rb_read(0), 0);

        drive.rb_write(130, 4);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);

        assert_eq!(drive.rb_read(0), 0xAB);
        assert_eq!(drive.rb_read(1), 0xCD);
        assert_eq!(drive.rb_read(127), 0xEF);
    }

    #[test]
    fn test_blank_disk_label_read_write() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_blank());

        let label = b"MyDisk";
        for (i, &b) in label.iter().enumerate() {
            drive.rb_write(i, b);
        }
        drive.rb_write(label.len(), 0);

        drive.rb_write(130, 2);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);

        for i in 0..128 {
            drive.rb_write(i, 0);
        }

        drive.rb_write(130, 1);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(&drive.databuf[..6], b"MyDisk");
    }

    #[test]
    fn test_serial_number_generation() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_blank());

        drive.rb_write(130, 3);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);

        let ser1 = std::str::from_utf8(&drive.databuf[..16])
            .unwrap()
            .to_string();
        assert_eq!(ser1.len(), 16);

        drive.rb_write(130, 3);
        drive.tick_self();
        let ser2 = std::str::from_utf8(&drive.databuf[..16])
            .unwrap()
            .to_string();
        assert_eq!(ser1, ser2);
    }

    #[test]
    fn test_system_boot_disk_readonly() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_forth_boot());

        drive.rb_write(130, 1);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(&drive.databuf[..11], b"System Disk");

        drive.rb_write(130, 2);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 255);

        drive.rb_write(130, 3);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(&drive.databuf[..16], b"0000000000000001");

        drive.rb_write(128, 0);
        drive.rb_write(129, 0);
        drive.rb_write(130, 4);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(drive.databuf[0], 0x18);

        drive.rb_write(130, 5);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 255);
    }

    #[test]
    fn test_system_extra_disk_readonly() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_forth_extra());

        drive.rb_write(130, 3);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(&drive.databuf[..16], b"0000000000000002");

        drive.rb_write(128, 0);
        drive.rb_write(129, 0);
        drive.rb_write(130, 4);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 0);
        assert_eq!(drive.databuf[0], 0x18);
    }

    #[test]
    fn test_invalid_sector_rejection() {
        let mut drive = DiskDrive::new();
        drive.insert_disk(FloppyDisk::new_blank());

        drive.rb_write(128, 1);
        drive.rb_write(129, 8);
        drive.rb_write(130, 4);
        drive.tick_self();
        assert_eq!(drive.rb_read(130), 255);
    }

    #[test]
    fn test_status_flags_and_activity_timeout() {
        let mut drive = DiskDrive::new();
        assert_eq!(drive.status_flags(), 0);

        drive.insert_disk(FloppyDisk::new_blank());
        assert_eq!(drive.status_flags(), 1);

        drive.rb_write(130, 1);
        drive.tick_self();
        assert_eq!(drive.status_flags(), 3);

        for _ in 0..ACCESS_TIME {
            drive.tick_self();
        }
        assert_eq!(drive.status_flags(), 1);
    }

    #[test]
    fn test_persistence_roundtrip_level5() {
        let mut drive = DiskDrive::new();
        let mut disk = FloppyDisk::new_blank();
        disk.set_label("SaveDisk");
        disk.write_sector(5, &[0x77; SECTOR_SIZE]);
        drive.insert_disk(disk);

        drive.rb_write(128, 5);
        drive.rb_write(129, 0);

        let serialized = serde_json::to_string(&drive).expect("serialization failed");

        let mut loaded: DiskDrive =
            serde_json::from_str(&serialized).expect("deserialization failed");

        assert!(loaded.has_disk);
        assert_eq!(loaded.rbaddr, 2);
        assert_eq!(loaded.sector, 5);

        loaded.rb_write(130, 4);
        loaded.tick_self();
        assert_eq!(loaded.rb_read(130), 0);
        assert_eq!(loaded.databuf[0], 0x77);
        assert_eq!(loaded.databuf[127], 0x77);

        loaded.rb_write(130, 1);
        loaded.tick_self();
        assert_eq!(&loaded.databuf[..8], b"SaveDisk");
    }
}
