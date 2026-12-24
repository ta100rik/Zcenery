use super::*;

#[test]
fn linux_offers_usb_and_removable_disks_but_never_the_system_disk_d186() {
    let json = r#"{"blockdevices":[
        {"path":"/dev/nvme0n1","size":512110190592,"model":"Samsung SSD","tran":"nvme","rm":false,"type":"disk"},
        {"path":"/dev/sdb","size":32015679488,"model":"SanDisk Ultra ","tran":"usb","rm":true,"type":"disk"},
        {"path":"/dev/sdc","size":"16008609792","model":null,"tran":"usb","rm":"0","type":"disk"},
        {"path":"/dev/sr0","size":1073741312,"model":"DVD","tran":"sata","rm":true,"type":"rom"},
        {"path":"/dev/sdd","size":64000000000,"model":"Boot stick","tran":"usb","rm":true,"type":"disk"}
    ]}"#;
    let disks = parse_lsblk(json, Some("/dev/sdd"), &|_| false);
    let paths: Vec<_> = disks.iter().map(|disk| disk.path.as_str()).collect();
    assert_eq!(paths, ["/dev/sdb", "/dev/sdc"]);
    assert_eq!(disks[0].label(), "SanDisk Ultra · 32.0 GB");
    assert_eq!(disks[1].name, "USB stick");
    assert_eq!(disks[0].short(), "sdb");
    assert!(parse_lsblk("not json", None, &|_| false).is_empty());
}

#[test]
fn linux_offers_an_sd_card_in_the_card_slot_but_not_built_in_emmc() {
    let json = r#"{"blockdevices":[
        {"path":"/dev/mmcblk0","size":31914983424,"model":null,"tran":null,"rm":false,"type":"disk"},
        {"path":"/dev/mmcblk1","size":62537072640,"model":null,"tran":null,"rm":false,"type":"disk"}
    ]}"#;
    let disks = parse_lsblk(json, None, &|path| path == "/dev/mmcblk0");
    assert_eq!(disks.len(), 1);
    assert_eq!(disks[0].path, "/dev/mmcblk0");
    assert_eq!(disks[0].name, "SD card");
}

#[test]
fn mac_reads_diskutils_list_d186() {
    let text = "/dev/disk4 (external, physical):
   #:                       TYPE NAME                    SIZE       IDENTIFIER
   0:     FDisk_partition_scheme                        *32.0 GB    disk4
   1:                 DOS_FAT_32 Zcenery                 2.1 GB     disk4s1

/dev/disk6 (external, physical):
   0:      GUID_partition_scheme                        *1.0 TB     disk6
";
    let disks = parse_diskutil(text);
    assert_eq!(disks.len(), 2);
    assert_eq!(disks[0].path, "/dev/disk4");
    assert_eq!(disks[0].bytes, 32_000_000_000);
    assert_eq!(disks[1].bytes, 1_000_000_000_000);
}

#[test]
fn windows_reads_one_disk_or_more_d186() {
    let one = r#"{"Number":2,"FriendlyName":"Kingston DataTraveler","Size":31042043904}"#;
    let disks = parse_windows(one);
    assert_eq!(disks.len(), 1);
    assert_eq!(disks[0].path, "2");
    let more =
        r#"[{"Number":2,"FriendlyName":"A","Size":1000},{"Number":3,"FriendlyName":"B","Size":0}]"#;
    assert_eq!(
        parse_windows(more).len(),
        1,
        "a disk without size is left out"
    );
    assert!(parse_windows("").is_empty());
}
