## 測れた回数（5 回中。syscalls は 1 回中）

| 条件 | x86_64 A | x86_64 A-prime | x86_64 B-wal | x86_64 B-delete | aarch64 A | aarch64 A-prime | aarch64 B-wal | aarch64 B-delete |
|---|---|---|---|---|---|---|---|---|
| small | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| large | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| small-mem256m | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| large-mem256m | 4 | 5 | 5 | 4 | 3 | 2 | 2 | 3 |
| large-rec | 5 | 4 | 5 | 5 | 5 | 5 | 5 | 5 |
| large-rec-mem256m | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| large-rec-writes | 4 | 5 | 5 | 5 | 4 | 4 | 5 | 5 |
| syscalls | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

## 録画の整合性（PASS の回数 / 測れた回数）

- 全体: 88 / 88 PASS

## バイナリサイズ (bytes)

- aarch64 A [15038664]
- aarch64 A-prime [15170192]
- aarch64 B-delete [17152616]
- aarch64 B-delete-16m [17152616]
- aarch64 B-delete-1m [17152616]
- aarch64 B-delete-4m [17152616]
- aarch64 B-wal [17152616]
- aarch64 B-wal-16m [17152616]
- aarch64 B-wal-1m [17152616]
- aarch64 B-wal-4m [17152616]
- x86_64 A [16657984]
- x86_64 A-prime [16785912]
- x86_64 B-delete [18936952]
- x86_64 B-delete-16m [18936952]
- x86_64 B-delete-1m [18936952]
- x86_64 B-delete-4m [18936952]
- x86_64 B-wal [18936952]
- x86_64 B-wal-16m [18936952]
- x86_64 B-wal-1m [18936952]
- x86_64 B-wal-4m [18936952]

## 判定: B-wal - A'（数は項目の数）

| CPU | 条件 | 合格 | 超過 | 判定できない | 欠測 | 使えない（nobarrier） |
|---|---|---|---|---|---|---|
| x86_64 | small | 9 | 0 | 8 | 0 | 3 |
| x86_64 | large | 6 | 0 | 11 | 0 | 3 |
| x86_64 | small-mem256m | 8 | 0 | 9 | 0 | 3 |
| x86_64 | large-mem256m | 4 | 1 | 12 | 0 | 3 |
| x86_64 | large-rec | 0 | 0 | 0 | 16 | 3 |
| x86_64 | large-rec-mem256m | 0 | 0 | 0 | 0 | 0 |
| x86_64 | large-rec-writes | 6 | 0 | 10 | 0 | 6 |
| x86_64 | syscalls | 18 | 0 | 0 | 0 | 0 |
| aarch64 | small | 7 | 0 | 10 | 0 | 3 |
| aarch64 | large | 6 | 0 | 11 | 0 | 3 |
| aarch64 | small-mem256m | 7 | 0 | 10 | 0 | 3 |
| aarch64 | large-mem256m | 0 | 0 | 0 | 17 | 3 |
| aarch64 | large-rec | 8 | 0 | 8 | 0 | 3 |
| aarch64 | large-rec-mem256m | 0 | 0 | 0 | 0 | 0 |
| aarch64 | large-rec-writes | 0 | 0 | 0 | 16 | 6 |
| aarch64 | syscalls | 18 | 0 | 0 | 0 | 0 |

### B-wal: 「判定できない」の内訳（参考。合否の規則には含まれない）

| CPU | 条件 | 全回が許容内 | 全回が超過 | 回で割れる |
|---|---|---|---|---|
| x86_64 | small | 3 | 0 | 5 |
| x86_64 | large | 8 | 0 | 3 |
| x86_64 | small-mem256m | 5 | 0 | 4 |
| x86_64 | large-mem256m | 8 | 0 | 4 |
| x86_64 | large-rec-writes | 8 | 0 | 2 |
| aarch64 | small | 6 | 0 | 4 |
| aarch64 | large | 6 | 0 | 5 |
| aarch64 | small-mem256m | 7 | 0 | 3 |
| aarch64 | large-rec | 6 | 0 | 2 |

### B-wal: 超過

| CPU | 条件 | scenario | metric | A' | B | 差の中央値 | 差の幅 | 許容 | n |
|---|---|---|---|---|---|---|---|---|---|
| x86_64 | large-mem256m | record_by_id | cpu_ms | 120.0 | 140.0 | 20.0 | 10.0 | 12.0 | 5 |

### B-wal: 判定できない

| CPU | 条件 | scenario | metric | A' | B | 差の中央値 | 差の幅 | 許容 | n |
|---|---|---|---|---|---|---|---|---|---|
| x86_64 | small | idle | pss | 108.4 MiB | 111.4 MiB | 5.9 MiB | 15.0 MiB | 8.0 MiB | 5 |
| x86_64 | small | program_by_id | cpu_ms | 60.0 | 50.0 | -20.0 | 40.0 | 6.0 | 5 |
| x86_64 | small | record_by_id | cpu_ms | 130.0 | 130.0 | 0.0 | 30.0 | 13.0 | 5 |
| x86_64 | small | records_list | cpu_ms | 1,560.0 | 900.0 | -580.0 | 410.0 | 156.0 | 5 |
| x86_64 | small | schedule_add | cpu_ms | 1,460.0 | 350.0 | -1,110.0 | 800.0 | 146.0 | 5 |
| x86_64 | small | schedule_delete | cpu_ms | 1,440.0 | 300.0 | -1,150.0 | 880.0 | 144.0 | 5 |
| x86_64 | small | schedules_list | cpu_ms | 80.0 | 80.0 | -10.0 | 50.0 | 8.0 | 5 |
| x86_64 | small | whole_run | peak_rss | 214.0 MiB | 215.1 MiB | 3.9 MiB | 37.7 MiB | 8.0 MiB | 5 |
| x86_64 | large | idle | pss | 128.9 MiB | 121.4 MiB | -9.0 MiB | 24.6 MiB | 8.0 MiB | 5 |
| x86_64 | large | program_by_id | cpu_ms | 60.0 | 50.0 | -10.0 | 30.0 | 6.0 | 5 |
| x86_64 | large | programs_all | cpu_ms | 48,730.0 | 48,600.0 | 2,540.0 | 5,410.0 | 4,873.0 | 5 |
| x86_64 | large | record_by_id | cpu_ms | 110.0 | 140.0 | 20.0 | 30.0 | 11.0 | 5 |
| x86_64 | large | records_list | cpu_ms | 150,620.0 | 86,520.0 | -58,060.0 | 45,140.0 | 15,062.0 | 5 |
| x86_64 | large | records_list | latency p99 | 156.2 | 94.5 | -61.7 | 46.5 | 31.2 | 5 |
| x86_64 | large | schedule_add | cpu_ms | 3,200.0 | 380.0 | -2,800.0 | 2,180.0 | 320.0 | 5 |
| x86_64 | large | schedule_delete | cpu_ms | 3,380.0 | 350.0 | -3,020.0 | 2,530.0 | 338.0 | 5 |
| x86_64 | large | schedules_list | cpu_ms | 2,520.0 | 2,850.0 | 100.0 | 740.0 | 252.0 | 5 |
| x86_64 | large | whole_run | cpu_ms | 223,400.0 | 146,330.0 | -69,040.0 | 52,070.0 | 22,340.0 | 5 |
| x86_64 | large | whole_run | peak_rss | 265.3 MiB | 235.9 MiB | -12.3 MiB | 43.6 MiB | 8.0 MiB | 5 |
| x86_64 | small-mem256m | idle | pss | 109.9 MiB | 108.9 MiB | -1.0 MiB | 26.6 MiB | 8.0 MiB | 5 |
| x86_64 | small-mem256m | program_by_id | cpu_ms | 50.0 | 50.0 | -10.0 | 40.0 | 5.0 | 5 |
| x86_64 | small-mem256m | programs_by_service | cpu_ms | 670.0 | 610.0 | -10.0 | 110.0 | 67.0 | 5 |
| x86_64 | small-mem256m | record_by_id | cpu_ms | 110.0 | 120.0 | 20.0 | 20.0 | 11.0 | 5 |
| x86_64 | small-mem256m | records_list | cpu_ms | 1,560.0 | 890.0 | -560.0 | 430.0 | 156.0 | 5 |
| x86_64 | small-mem256m | schedule_add | cpu_ms | 1,460.0 | 360.0 | -1,100.0 | 750.0 | 146.0 | 5 |
| x86_64 | small-mem256m | schedule_delete | cpu_ms | 1,470.0 | 310.0 | -1,160.0 | 840.0 | 147.0 | 5 |
| x86_64 | small-mem256m | schedules_list | cpu_ms | 80.0 | 70.0 | -10.0 | 40.0 | 8.0 | 5 |
| x86_64 | small-mem256m | whole_run | peak_rss | 210.5 MiB | 194.4 MiB | 2.9 MiB | 25.4 MiB | 8.0 MiB | 5 |
| x86_64 | large-mem256m | idle | pss | 138.0 MiB | 120.2 MiB | -12.8 MiB | 10.1 MiB | 8.0 MiB | 5 |
| x86_64 | large-mem256m | program_by_id | cpu_ms | 40.0 | 40.0 | 0.0 | 30.0 | 4.0 | 5 |
| x86_64 | large-mem256m | programs_all | cpu_ms | 49,220.0 | 48,140.0 | 3,750.0 | 6,060.0 | 4,922.0 | 5 |
| x86_64 | large-mem256m | programs_all | latency p99 | 60.9 | 62.1 | 8.9 | 12.6 | 12.2 | 5 |
| x86_64 | large-mem256m | programs_by_service | cpu_ms | 610.0 | 630.0 | 0.0 | 100.0 | 61.0 | 5 |
| x86_64 | large-mem256m | records_list | cpu_ms | 169,780.0 | 91,440.0 | -100,670.0 | 116,580.0 | 16,978.0 | 5 |
| x86_64 | large-mem256m | records_list | latency p99 | 782.1 | 117.4 | -708.3 | 1,591.3 | 156.4 | 5 |
| x86_64 | large-mem256m | schedule_add | cpu_ms | 3,230.0 | 380.0 | -2,830.0 | 2,290.0 | 323.0 | 5 |
| x86_64 | large-mem256m | schedule_delete | cpu_ms | 3,420.0 | 340.0 | -3,060.0 | 2,630.0 | 342.0 | 5 |
| x86_64 | large-mem256m | schedules_list | cpu_ms | 2,880.0 | 2,580.0 | 40.0 | 430.0 | 288.0 | 5 |
| x86_64 | large-mem256m | whole_run | cpu_ms | 255,320.0 | 153,980.0 | -113,020.0 | 122,850.0 | 25,532.0 | 5 |
| x86_64 | large-mem256m | whole_run | peak_rss | 234.9 MiB | 238.1 MiB | -6.2 MiB | 51.0 MiB | 8.0 MiB | 5 |
| x86_64 | large-rec-writes | programs_by_service (after stop) | latency p99 | 105.5 | 94.3 | -11.2 | 349.9 | 21.1 | 5 |
| x86_64 | large-rec-writes | programs_by_service (before recording) | latency p99 | 6.3 | 2.2 | -4.5 | 19.5 | 5.0 | 5 |
| x86_64 | large-rec-writes | programs_by_service (recording) | latency p99 | 6.5 | 2.7 | -3.8 | 8.0 | 5.0 | 5 |
| x86_64 | large-rec-writes | record_by_id (after stop) | latency p99 | 199.1 | 87.2 | -181.4 | 1,125.4 | 39.8 | 5 |
| x86_64 | large-rec-writes | record_by_id (before recording) | latency p99 | 252.3 | 7.7 | -234.5 | 426.4 | 50.5 | 5 |
| x86_64 | large-rec-writes | record_by_id (recording) | latency p99 | 314.8 | 78.7 | -259.6 | 325.6 | 63.0 | 5 |
| x86_64 | large-rec-writes | records_list (after stop) | latency p99 | 380.8 | 233.5 | -147.4 | 340.1 | 76.2 | 5 |
| x86_64 | large-rec-writes | records_list (before recording) | latency p99 | 429.0 | 121.0 | -227.6 | 477.8 | 85.8 | 5 |
| x86_64 | large-rec-writes | records_list (recording) | latency p99 | 326.7 | 152.7 | -179.8 | 192.2 | 65.3 | 5 |
| x86_64 | large-rec-writes | whole_run | peak_rss | 622.7 MiB | 338.3 MiB | -280.2 MiB | 288.3 MiB | 8.0 MiB | 5 |
| aarch64 | small | idle | pss | 105.6 MiB | 103.7 MiB | 1.0 MiB | 12.7 MiB | 8.0 MiB | 5 |
| aarch64 | small | program_by_id | cpu_ms | 90.0 | 90.0 | 0.0 | 20.0 | 9.0 | 5 |
| aarch64 | small | programs_all | latency p99 | 59.1 | 61.7 | -0.5 | 14.0 | 11.8 | 5 |
| aarch64 | small | programs_by_service | cpu_ms | 800.0 | 900.0 | 0.0 | 260.0 | 80.0 | 5 |
| aarch64 | small | record_by_id | cpu_ms | 200.0 | 210.0 | 0.0 | 30.0 | 20.0 | 5 |
| aarch64 | small | records_list | cpu_ms | 1,650.0 | 1,170.0 | -420.0 | 210.0 | 165.0 | 5 |
| aarch64 | small | schedule_add | cpu_ms | 1,990.0 | 530.0 | -1,460.0 | 1,040.0 | 199.0 | 5 |
| aarch64 | small | schedule_delete | cpu_ms | 2,040.0 | 480.0 | -1,560.0 | 1,090.0 | 204.0 | 5 |
| aarch64 | small | schedules_list | cpu_ms | 140.0 | 150.0 | 10.0 | 30.0 | 14.0 | 5 |
| aarch64 | small | whole_run | peak_rss | 195.4 MiB | 214.3 MiB | 3.3 MiB | 40.6 MiB | 8.0 MiB | 5 |
| aarch64 | large | idle | pss | 145.4 MiB | 116.7 MiB | -29.4 MiB | 32.0 MiB | 8.0 MiB | 5 |
| aarch64 | large | program_by_id | cpu_ms | 90.0 | 100.0 | 0.0 | 20.0 | 9.0 | 5 |
| aarch64 | large | programs_all | latency p99 | 63.2 | 60.9 | -6.6 | 14.7 | 12.6 | 5 |
| aarch64 | large | programs_by_service | cpu_ms | 910.0 | 900.0 | -10.0 | 310.0 | 91.0 | 5 |
| aarch64 | large | record_by_id | cpu_ms | 190.0 | 200.0 | 0.0 | 80.0 | 19.0 | 5 |
| aarch64 | large | records_list | cpu_ms | 147,570.0 | 94,420.0 | -53,150.0 | 22,400.0 | 14,757.0 | 5 |
| aarch64 | large | schedule_add | cpu_ms | 4,600.0 | 600.0 | -3,980.0 | 3,100.0 | 460.0 | 5 |
| aarch64 | large | schedule_delete | cpu_ms | 4,790.0 | 550.0 | -4,240.0 | 3,410.0 | 479.0 | 5 |
| aarch64 | large | schedules_list | cpu_ms | 3,750.0 | 3,380.0 | -360.0 | 2,300.0 | 375.0 | 5 |
| aarch64 | large | whole_run | cpu_ms | 239,160.0 | 171,430.0 | -67,730.0 | 36,610.0 | 23,916.0 | 5 |
| aarch64 | large | whole_run | peak_rss | 267.8 MiB | 258.3 MiB | -7.7 MiB | 84.6 MiB | 8.0 MiB | 5 |
| aarch64 | small-mem256m | idle | pss | 108.2 MiB | 108.0 MiB | 0.7 MiB | 12.4 MiB | 8.0 MiB | 5 |
| aarch64 | small-mem256m | program_by_id | cpu_ms | 90.0 | 90.0 | 0.0 | 30.0 | 9.0 | 5 |
| aarch64 | small-mem256m | programs_all | latency p99 | 59.5 | 59.6 | -0.4 | 15.4 | 11.9 | 5 |
| aarch64 | small-mem256m | programs_by_service | cpu_ms | 830.0 | 840.0 | -10.0 | 220.0 | 83.0 | 5 |
| aarch64 | small-mem256m | record_by_id | cpu_ms | 190.0 | 200.0 | 10.0 | 30.0 | 19.0 | 5 |
| aarch64 | small-mem256m | records_list | cpu_ms | 1,660.0 | 1,170.0 | -490.0 | 180.0 | 166.0 | 5 |
| aarch64 | small-mem256m | schedule_add | cpu_ms | 2,020.0 | 510.0 | -1,510.0 | 1,080.0 | 202.0 | 5 |
| aarch64 | small-mem256m | schedule_delete | cpu_ms | 2,060.0 | 460.0 | -1,600.0 | 1,160.0 | 206.0 | 5 |
| aarch64 | small-mem256m | schedules_list | cpu_ms | 130.0 | 140.0 | -10.0 | 40.0 | 13.0 | 5 |
| aarch64 | small-mem256m | whole_run | peak_rss | 217.5 MiB | 214.0 MiB | 1.2 MiB | 14.2 MiB | 8.0 MiB | 5 |
| aarch64 | large-rec | programs_by_service (after stop) | latency p99 | 10.1 | 10.7 | 0.2 | 127.0 | 5.0 | 5 |
| aarch64 | large-rec | record_by_id (after stop) | latency p99 | 113.8 | 15.0 | -108.6 | 485.5 | 22.8 | 5 |
| aarch64 | large-rec | record_by_id (before recording) | latency p99 | 269.7 | 49.3 | -220.4 | 436.7 | 53.9 | 5 |
| aarch64 | large-rec | record_by_id (recording) | latency p99 | 126.5 | 13.4 | -112.3 | 278.0 | 25.3 | 5 |
| aarch64 | large-rec | records_list (after stop) | latency p99 | 267.3 | 235.5 | -52.5 | 210.0 | 53.5 | 5 |
| aarch64 | large-rec | records_list (before recording) | latency p99 | 226.8 | 141.6 | -87.1 | 179.8 | 45.4 | 5 |
| aarch64 | large-rec | records_list (recording) | latency p99 | 191.0 | 119.2 | -74.5 | 63.7 | 38.2 | 5 |
| aarch64 | large-rec | whole_run | peak_rss | 439.6 MiB | 310.8 MiB | -142.4 MiB | 183.5 MiB | 8.0 MiB | 5 |

## 判定: B-delete - A'（数は項目の数）

| CPU | 条件 | 合格 | 超過 | 判定できない | 欠測 | 使えない（nobarrier） |
|---|---|---|---|---|---|---|
| x86_64 | small | 9 | 0 | 8 | 0 | 3 |
| x86_64 | large | 6 | 0 | 11 | 0 | 3 |
| x86_64 | small-mem256m | 7 | 0 | 10 | 0 | 3 |
| x86_64 | large-mem256m | 0 | 0 | 0 | 17 | 3 |
| x86_64 | large-rec | 0 | 0 | 0 | 16 | 3 |
| x86_64 | large-rec-mem256m | 0 | 0 | 0 | 0 | 0 |
| x86_64 | large-rec-writes | 6 | 0 | 10 | 0 | 6 |
| x86_64 | syscalls | 15 | 3 | 0 | 0 | 0 |
| aarch64 | small | 10 | 0 | 7 | 0 | 3 |
| aarch64 | large | 4 | 0 | 13 | 0 | 3 |
| aarch64 | small-mem256m | 9 | 0 | 8 | 0 | 3 |
| aarch64 | large-mem256m | 0 | 0 | 0 | 17 | 3 |
| aarch64 | large-rec | 8 | 0 | 8 | 0 | 3 |
| aarch64 | large-rec-mem256m | 0 | 0 | 0 | 0 | 0 |
| aarch64 | large-rec-writes | 0 | 0 | 0 | 16 | 6 |
| aarch64 | syscalls | 15 | 3 | 0 | 0 | 0 |

### B-delete: 「判定できない」の内訳（参考。合否の規則には含まれない）

| CPU | 条件 | 全回が許容内 | 全回が超過 | 回で割れる |
|---|---|---|---|---|
| x86_64 | small | 3 | 0 | 5 |
| x86_64 | large | 8 | 0 | 3 |
| x86_64 | small-mem256m | 7 | 0 | 3 |
| x86_64 | large-rec-writes | 9 | 0 | 1 |
| aarch64 | small | 5 | 0 | 2 |
| aarch64 | large | 9 | 0 | 4 |
| aarch64 | small-mem256m | 3 | 0 | 5 |
| aarch64 | large-rec | 5 | 0 | 3 |

### B-delete: 超過

| CPU | 条件 | scenario | metric | A' | B | 差の中央値 | 差の幅 | 許容 | n |
|---|---|---|---|---|---|---|---|---|---|
| x86_64 | syscalls | schedule_add | syscall_fsync | 40.0 | 100.0 | 60.0 | 0.0 | 0.0 | 1 |
| x86_64 | syscalls | schedule_delete | syscall_fsync | 40.0 | 100.0 | 60.0 | 0.0 | 0.0 | 1 |
| x86_64 | syscalls | startup | syscall_fsync | 472.0 | 511.0 | 39.0 | 0.0 | 0.0 | 1 |
| aarch64 | syscalls | schedule_add | syscall_fsync | 40.0 | 100.0 | 60.0 | 0.0 | 0.0 | 1 |
| aarch64 | syscalls | schedule_delete | syscall_fsync | 40.0 | 100.0 | 60.0 | 0.0 | 0.0 | 1 |
| aarch64 | syscalls | startup | syscall_fsync | 472.0 | 511.0 | 39.0 | 0.0 | 0.0 | 1 |

### B-delete: 判定できない

| CPU | 条件 | scenario | metric | A' | B | 差の中央値 | 差の幅 | 許容 | n |
|---|---|---|---|---|---|---|---|---|---|
| x86_64 | small | idle | pss | 108.4 MiB | 106.8 MiB | -2.4 MiB | 21.3 MiB | 8.0 MiB | 5 |
| x86_64 | small | program_by_id | cpu_ms | 60.0 | 40.0 | -10.0 | 50.0 | 6.0 | 5 |
| x86_64 | small | record_by_id | cpu_ms | 130.0 | 120.0 | 0.0 | 40.0 | 13.0 | 5 |
| x86_64 | small | records_list | cpu_ms | 1,560.0 | 900.0 | -600.0 | 400.0 | 156.0 | 5 |
| x86_64 | small | schedule_add | cpu_ms | 1,460.0 | 530.0 | -940.0 | 740.0 | 146.0 | 5 |
| x86_64 | small | schedule_delete | cpu_ms | 1,440.0 | 510.0 | -940.0 | 840.0 | 144.0 | 5 |
| x86_64 | small | schedules_list | cpu_ms | 80.0 | 70.0 | -10.0 | 40.0 | 8.0 | 5 |
| x86_64 | small | whole_run | peak_rss | 214.0 MiB | 191.0 MiB | -23.0 MiB | 48.3 MiB | 8.0 MiB | 5 |
| x86_64 | large | idle | pss | 128.9 MiB | 122.7 MiB | -6.6 MiB | 13.4 MiB | 8.0 MiB | 5 |
| x86_64 | large | program_by_id | cpu_ms | 60.0 | 50.0 | -10.0 | 60.0 | 6.0 | 5 |
| x86_64 | large | programs_all | cpu_ms | 48,730.0 | 43,740.0 | -290.0 | 8,810.0 | 4,873.0 | 5 |
| x86_64 | large | programs_all | latency p99 | 59.9 | 52.8 | -0.7 | 16.9 | 12.0 | 5 |
| x86_64 | large | record_by_id | cpu_ms | 110.0 | 120.0 | 10.0 | 30.0 | 11.0 | 5 |
| x86_64 | large | records_list | cpu_ms | 150,620.0 | 87,960.0 | -56,900.0 | 44,610.0 | 15,062.0 | 5 |
| x86_64 | large | records_list | latency p99 | 156.2 | 96.8 | -59.5 | 43.5 | 31.2 | 5 |
| x86_64 | large | schedule_add | cpu_ms | 3,200.0 | 590.0 | -2,610.0 | 2,130.0 | 320.0 | 5 |
| x86_64 | large | schedule_delete | cpu_ms | 3,380.0 | 540.0 | -2,840.0 | 2,490.0 | 338.0 | 5 |
| x86_64 | large | whole_run | cpu_ms | 223,400.0 | 148,850.0 | -72,640.0 | 46,980.0 | 22,340.0 | 5 |
| x86_64 | large | whole_run | peak_rss | 265.3 MiB | 248.9 MiB | -16.1 MiB | 42.2 MiB | 8.0 MiB | 5 |
| x86_64 | small-mem256m | idle | pss | 109.9 MiB | 107.7 MiB | 0.5 MiB | 8.6 MiB | 8.0 MiB | 5 |
| x86_64 | small-mem256m | program_by_id | cpu_ms | 50.0 | 40.0 | -20.0 | 30.0 | 5.0 | 5 |
| x86_64 | small-mem256m | programs_all | cpu_ms | 49,940.0 | 45,470.0 | -440.0 | 6,150.0 | 4,994.0 | 5 |
| x86_64 | small-mem256m | programs_by_service | cpu_ms | 670.0 | 630.0 | 20.0 | 80.0 | 67.0 | 5 |
| x86_64 | small-mem256m | record_by_id | cpu_ms | 110.0 | 150.0 | 30.0 | 30.0 | 11.0 | 5 |
| x86_64 | small-mem256m | records_list | cpu_ms | 1,560.0 | 900.0 | -550.0 | 440.0 | 156.0 | 5 |
| x86_64 | small-mem256m | schedule_add | cpu_ms | 1,460.0 | 530.0 | -930.0 | 690.0 | 146.0 | 5 |
| x86_64 | small-mem256m | schedule_delete | cpu_ms | 1,470.0 | 510.0 | -960.0 | 780.0 | 147.0 | 5 |
| x86_64 | small-mem256m | schedules_list | cpu_ms | 80.0 | 70.0 | 0.0 | 70.0 | 8.0 | 5 |
| x86_64 | small-mem256m | whole_run | peak_rss | 210.5 MiB | 218.6 MiB | 1.3 MiB | 23.8 MiB | 8.0 MiB | 5 |
| x86_64 | large-rec-writes | programs_by_service (after stop) | latency p99 | 105.5 | 46.5 | -59.0 | 355.9 | 21.1 | 5 |
| x86_64 | large-rec-writes | programs_by_service (before recording) | latency p99 | 6.3 | 2.2 | -4.6 | 20.3 | 5.0 | 5 |
| x86_64 | large-rec-writes | programs_by_service (recording) | latency p99 | 6.5 | 2.6 | -3.8 | 8.0 | 5.0 | 5 |
| x86_64 | large-rec-writes | record_by_id (after stop) | latency p99 | 199.1 | 183.5 | -54.4 | 1,000.1 | 39.8 | 5 |
| x86_64 | large-rec-writes | record_by_id (before recording) | latency p99 | 252.3 | 58.2 | -182.5 | 377.9 | 50.5 | 5 |
| x86_64 | large-rec-writes | record_by_id (recording) | latency p99 | 314.8 | 94.9 | -223.1 | 305.1 | 63.0 | 5 |
| x86_64 | large-rec-writes | records_list (after stop) | latency p99 | 380.8 | 295.3 | -85.6 | 242.9 | 76.2 | 5 |
| x86_64 | large-rec-writes | records_list (before recording) | latency p99 | 429.0 | 161.3 | -198.6 | 403.5 | 85.8 | 5 |
| x86_64 | large-rec-writes | records_list (recording) | latency p99 | 326.7 | 180.1 | -130.1 | 148.9 | 65.3 | 5 |
| x86_64 | large-rec-writes | whole_run | peak_rss | 622.7 MiB | 312.8 MiB | -309.9 MiB | 327.5 MiB | 8.0 MiB | 5 |
| aarch64 | small | idle | pss | 105.6 MiB | 105.1 MiB | 2.8 MiB | 8.4 MiB | 8.0 MiB | 5 |
| aarch64 | small | program_by_id | cpu_ms | 90.0 | 90.0 | 0.0 | 30.0 | 9.0 | 5 |
| aarch64 | small | programs_by_service | cpu_ms | 800.0 | 870.0 | 10.0 | 270.0 | 80.0 | 5 |
| aarch64 | small | schedule_add | cpu_ms | 1,990.0 | 820.0 | -1,170.0 | 660.0 | 199.0 | 5 |
| aarch64 | small | schedule_delete | cpu_ms | 2,040.0 | 770.0 | -1,270.0 | 680.0 | 204.0 | 5 |
| aarch64 | small | schedules_list | cpu_ms | 140.0 | 140.0 | 0.0 | 20.0 | 14.0 | 5 |
| aarch64 | small | whole_run | peak_rss | 195.4 MiB | 219.4 MiB | 22.3 MiB | 31.0 MiB | 8.0 MiB | 5 |
| aarch64 | large | idle | pss | 145.4 MiB | 120.2 MiB | -27.0 MiB | 36.3 MiB | 8.0 MiB | 5 |
| aarch64 | large | program_by_id | cpu_ms | 90.0 | 90.0 | 0.0 | 20.0 | 9.0 | 5 |
| aarch64 | large | programs_all | cpu_ms | 52,950.0 | 55,450.0 | -870.0 | 7,000.0 | 5,295.0 | 5 |
| aarch64 | large | programs_all | latency p99 | 63.2 | 61.1 | -6.1 | 13.9 | 12.6 | 5 |
| aarch64 | large | programs_by_service | cpu_ms | 910.0 | 860.0 | -50.0 | 150.0 | 91.0 | 5 |
| aarch64 | large | record_by_id | cpu_ms | 190.0 | 230.0 | 10.0 | 60.0 | 19.0 | 5 |
| aarch64 | large | records_list | cpu_ms | 147,570.0 | 93,840.0 | -53,730.0 | 22,590.0 | 14,757.0 | 5 |
| aarch64 | large | schedule_add | cpu_ms | 4,600.0 | 860.0 | -3,740.0 | 2,960.0 | 460.0 | 5 |
| aarch64 | large | schedule_delete | cpu_ms | 4,790.0 | 840.0 | -3,950.0 | 3,260.0 | 479.0 | 5 |
| aarch64 | large | schedules_list | cpu_ms | 3,750.0 | 3,190.0 | 230.0 | 3,520.0 | 375.0 | 5 |
| aarch64 | large | schedules_list | latency p99 | 4.6 | 3.9 | 0.3 | 5.6 | 5.0 | 5 |
| aarch64 | large | whole_run | cpu_ms | 239,160.0 | 172,590.0 | -65,880.0 | 39,320.0 | 23,916.0 | 5 |
| aarch64 | large | whole_run | peak_rss | 267.8 MiB | 261.5 MiB | -4.3 MiB | 59.7 MiB | 8.0 MiB | 5 |
| aarch64 | small-mem256m | idle | pss | 108.2 MiB | 109.2 MiB | 1.3 MiB | 10.9 MiB | 8.0 MiB | 5 |
| aarch64 | small-mem256m | program_by_id | cpu_ms | 90.0 | 100.0 | 10.0 | 20.0 | 9.0 | 5 |
| aarch64 | small-mem256m | programs_by_service | cpu_ms | 830.0 | 860.0 | 20.0 | 160.0 | 83.0 | 5 |
| aarch64 | small-mem256m | record_by_id | cpu_ms | 190.0 | 250.0 | 20.0 | 60.0 | 19.0 | 5 |
| aarch64 | small-mem256m | schedule_add | cpu_ms | 2,020.0 | 820.0 | -1,200.0 | 790.0 | 202.0 | 5 |
| aarch64 | small-mem256m | schedule_delete | cpu_ms | 2,060.0 | 770.0 | -1,290.0 | 830.0 | 206.0 | 5 |
| aarch64 | small-mem256m | schedules_list | cpu_ms | 130.0 | 150.0 | -10.0 | 40.0 | 13.0 | 5 |
| aarch64 | small-mem256m | whole_run | peak_rss | 217.5 MiB | 219.0 MiB | 2.2 MiB | 43.3 MiB | 8.0 MiB | 5 |
| aarch64 | large-rec | programs_by_service (after stop) | latency p99 | 10.1 | 10.5 | 0.1 | 7.6 | 5.0 | 5 |
| aarch64 | large-rec | record_by_id (after stop) | latency p99 | 113.8 | 70.1 | -81.2 | 419.0 | 22.8 | 5 |
| aarch64 | large-rec | record_by_id (before recording) | latency p99 | 269.7 | 7.9 | -266.3 | 351.2 | 53.9 | 5 |
| aarch64 | large-rec | record_by_id (recording) | latency p99 | 126.5 | 32.6 | -80.4 | 267.1 | 25.3 | 5 |
| aarch64 | large-rec | records_list (after stop) | latency p99 | 267.3 | 256.0 | -32.5 | 193.8 | 53.5 | 5 |
| aarch64 | large-rec | records_list (before recording) | latency p99 | 226.8 | 123.2 | -43.1 | 201.8 | 45.4 | 5 |
| aarch64 | large-rec | records_list (recording) | latency p99 | 191.0 | 123.3 | -61.4 | 115.7 | 38.2 | 5 |
| aarch64 | large-rec | whole_run | peak_rss | 439.6 MiB | 314.4 MiB | -125.3 MiB | 153.5 MiB | 8.0 MiB | 5 |

## 主な値（各回の中央値 [最小–最大]（回数）。- は測れず。メモリは MiB、バイト数は bytes、時間は ms）

「起動」「予約追加」「録画開始」の時間は書き込みを伴うので、この runner（nobarrier）では比較に使わない。


### x86_64 small

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 577.8 [404.4–1,231.8] (5) | 589.8 [402.7–1,573.0] (5) | 530.8 [393.5–1,418.7] (5) | 533.9 [390.5–1,409.6] (5) |
| idle pss | 108.2 [103.6–110.4] (5) | 108.4 [99.9–112.9] (5) | 111.4 [108.9–118.8] (5) | 106.8 [100.9–115.1] (5) |
| whole_run peak_rss | 212.3 [189.9–224.5] (5) | 214.0 [188.6–221.4] (5) | 215.1 [193.3–235.3] (5) | 191.0 [190.3–218.4] (5) |
| whole_run cpu_ms | 66,080.0 [53,660.0–86,710.0] (5) | 55,550.0 [48,460.0–77,710.0] (5) | 52,590.0 [47,350.0–75,400.0] (5) | 52,920.0 [47,030.0–76,740.0] (5) |
| schedule_add latency p99 | 9.9 [8.2–11.0] (5) | 9.9 [8.4–11.3] (5) | 1.4 [0.7–2.5] (5) | 3.3 [1.1–4.4] (5) |
| records_list latency p99 | 5.0 [4.7–6.6] (5) | 1.8 [1.5–2.2] (5) | 1.2 [1.0–1.4] (5) | 1.2 [1.0–1.4] (5) |

### x86_64 large

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 3,885.0 [2,036.9–6,051.5] (5) | 3,809.4 [1,945.0–5,712.4] (5) | 735.4 [541.1–1,754.8] (5) | 843.9 [545.4–1,962.9] (5) |
| idle pss | 116.9 [103.1–120.7] (5) | 128.9 [120.4–144.6] (5) | 121.4 [117.7–128.3] (5) | 122.7 [119.1–130.4] (5) |
| whole_run peak_rss | 252.2 [223.0–257.3] (5) | 265.3 [240.6–277.9] (5) | 235.9 [223.1–262.7] (5) | 248.9 [243.9–258.8] (5) |
| whole_run cpu_ms | 579,470.0 [467,420.0–660,680.0] (5) | 223,400.0 [165,520.0–277,290.0] (5) | 146,330.0 [125,280.0–184,980.0] (5) | 148,850.0 [123,320.0–188,110.0] (5) |
| schedule_add latency p99 | 16.9 [15.3–21.0] (5) | 19.6 [15.6–21.1] (5) | 1.5 [1.4–3.4] (5) | 2.9 [1.3–4.5] (5) |
| records_list latency p99 | 469.3 [396.8–581.8] (5) | 156.2 [102.9–195.8] (5) | 94.5 [68.6–115.1] (5) | 96.8 [70.6–120.1] (5) |

### x86_64 small-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 563.9 [406.6–1,237.0] (5) | 630.3 [411.3–1,235.6] (5) | 538.0 [399.2–1,429.6] (5) | 535.2 [399.5–1,469.0] (5) |
| idle pss | 111.4 [103.3–115.5] (5) | 109.9 [104.5–115.1] (5) | 108.9 [98.1–116.4] (5) | 107.7 [106.5–111.8] (5) |
| whole_run peak_rss | 202.3 [194.1–228.5] (5) | 210.5 [188.5–221.2] (5) | 194.4 [190.5–224.6] (5) | 218.6 [192.3–221.5] (5) |
| whole_run cpu_ms | 66,810.0 [55,100.0–88,350.0] (5) | 61,040.0 [50,270.0–78,390.0] (5) | 58,190.0 [49,720.0–75,090.0] (5) | 53,860.0 [47,430.0–76,330.0] (5) |
| schedule_add latency p99 | 9.9 [8.1–63.1] (5) | 9.9 [8.5–11.3] (5) | 1.4 [0.8–2.2] (5) | 3.4 [1.1–3.9] (5) |
| records_list latency p99 | 4.9 [4.1–6.9] (5) | 1.8 [1.5–2.2] (5) | 1.2 [1.0–1.4] (5) | 1.1 [1.1–1.4] (5) |

### x86_64 large-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 4,703.4 [2,070.7–6,068.2] (4) | 3,876.3 [1,953.1–5,774.2] (5) | 739.1 [546.7–1,746.0] (5) | 1,097.1 [561.3–2,005.6] (4) |
| idle pss | 119.7 [109.5–120.6] (4) | 138.0 [127.2–143.8] (5) | 120.2 [116.6–131.1] (5) | 128.4 [116.5–131.5] (4) |
| whole_run peak_rss | 222.9 [217.3–235.3] (4) | 234.9 [221.0–254.4] (5) | 238.1 [225.3–255.7] (5) | 233.7 [224.3–252.5] (4) |
| whole_run cpu_ms | 648,590.0 [552,040.0–876,370.0] (4) | 255,320.0 [201,650.0–378,110.0] (5) | 153,980.0 [131,830.0–198,570.0] (5) | 167,075.0 [130,650.0–248,240.0] (4) |
| schedule_add latency p99 | 18.4 [15.2–21.0] (4) | 19.6 [15.5–21.6] (5) | 1.8 [1.1–2.7] (5) | 4.0 [1.2–4.4] (4) |
| records_list latency p99 | 1,979.2 [876.8–2,186.1] (4) | 782.1 [132.6–1,783.5] (5) | 117.4 [73.8–161.5] (5) | 113.8 [72.6–444.0] (4) |

### x86_64 large-rec

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| whole_run peak_rss | 304.4 [288.2–356.6] (5) | 488.4 [463.0–631.5] (4) | 315.6 [301.2–322.8] (5) | 317.4 [282.6–325.6] (5) |
| whole_run cpu_ms | 277,660.0 [256,020.0–278,720.0] (5) | 175,740.0 [158,040.0–190,340.0] (4) | 126,660.0 [118,820.0–140,030.0] (5) | 126,820.0 [118,480.0–140,620.0] (5) |
| recording start_delay p50 | 27.0 [22.0–37.6] (5) | 29.8 [25.5–44.6] (4) | 33.5 [25.8–40.7] (5) | 28.9 [22.0–37.6] (5) |
| recording start_delay max | 591.6 [356.5–919.1] (5) | 267.6 [114.6–546.4] (4) | 134.9 [43.9–425.2] (5) | 101.8 [40.5–602.5] (5) |
| recording stop_delay p50 | -0.7 [-5.8–2.1] (5) | -4.6 [-9.0–-0.7] (4) | -6.0 [-8.8–-3.5] (5) | -3.5 [-6.8–-1.2] (5) |
| recording lost_packets max | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (4) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) |

### x86_64 large-rec-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|


### x86_64 large-rec-writes

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| whole_run peak_rss | 300.4 [296.4–321.7] (4) | 622.7 [397.5–707.8] (5) | 338.3 [316.3–342.5] (5) | 312.8 [304.1–321.4] (5) |
| whole_run cpu_ms | 275,990.0 [260,260.0–283,110.0] (4) | 176,760.0 [166,890.0–198,760.0] (5) | 128,360.0 [120,790.0–142,010.0] (5) | 128,700.0 [120,740.0–143,060.0] (5) |
| recording start_delay p50 | 27.1 [24.0–30.5] (4) | 32.4 [25.7–46.4] (5) | 27.2 [25.1–36.0] (5) | 27.7 [22.6–43.1] (5) |
| recording start_delay max | 382.6 [294.8–524.4] (4) | 343.9 [112.7–495.6] (5) | 97.0 [69.0–387.4] (5) | 123.0 [35.4–525.7] (5) |
| recording stop_delay p50 | 2.5 [-5.6–4.5] (4) | -3.6 [-6.9–-1.4] (5) | -5.5 [-6.5–-2.4] (5) | -5.2 [-6.9–-2.0] (5) |
| recording lost_packets max | 0.0 [0.0–0.0] (4) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) |

### x86_64 syscalls

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| idle pss | 111.1 [111.1–111.1] (1) | 134.7 [134.7–134.7] (1) | 130.5 [130.5–130.5] (1) | 127.3 [127.3–127.3] (1) |
| whole_run peak_rss | 238.5 [238.5–238.5] (1) | 247.2 [247.2–247.2] (1) | 241.2 [241.2–241.2] (1) | 225.2 [225.2–225.2] (1) |
| whole_run cpu_ms | 13,210.0 [13,210.0–13,210.0] (1) | 7,800.0 [7,800.0–7,800.0] (1) | 4,420.0 [4,420.0–4,420.0] (1) | 4,340.0 [4,340.0–4,340.0] (1) |
| schedule_add latency p99 | 13.8 [13.8–13.8] (1) | 11.2 [11.2–11.2] (1) | 3.0 [3.0–3.0] (1) | 2.7 [2.7–2.7] (1) |
| records_list latency p99 | 438.8 [438.8–438.8] (1) | 196.3 [196.3–196.3] (1) | 119.9 [119.9–119.9] (1) | 121.0 [121.0–121.0] (1) |
| schedule_add file_write_bytes | 33,127,120.0 [33,127,120.0–33,127,120.0] (1) | 33,121,300.0 [33,121,300.0–33,121,300.0] (1) | 741,600.0 [741,600.0–741,600.0] (1) | 1,511,032.0 [1,511,032.0–1,511,032.0] (1) |
| schedule_add syscall_fsync | 20.0 [20.0–20.0] (1) | 40.0 [40.0–40.0] (1) | 20.0 [20.0–20.0] (1) | 100.0 [100.0–100.0] (1) |

### aarch64 small

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 514.8 [365.5–709.7] (5) | 494.1 [364.6–681.8] (5) | 470.6 [346.5–828.1] (5) | 471.7 [349.1–778.6] (5) |
| idle pss | 107.1 [95.7–111.4] (5) | 105.6 [99.8–107.6] (5) | 103.7 [102.7–113.8] (5) | 105.1 [102.6–111.9] (5) |
| whole_run peak_rss | 216.5 [187.8–226.3] (5) | 195.4 [191.8–221.7] (5) | 214.3 [189.4–219.1] (5) | 219.4 [209.3–222.6] (5) |
| whole_run cpu_ms | 73,380.0 [52,790.0–77,830.0] (5) | 66,940.0 [51,080.0–76,510.0] (5) | 65,050.0 [44,860.0–71,140.0] (5) | 66,350.0 [47,780.0–72,450.0] (5) |
| schedule_add latency p99 | 9.0 [6.4–56.7] (5) | 8.0 [6.5–9.0] (5) | 1.4 [0.7–1.9] (5) | 2.5 [1.7–5.8] (5) |
| records_list latency p99 | 5.3 [3.3–5.9] (5) | 2.1 [1.3–2.3] (5) | 1.5 [0.9–1.6] (5) | 1.5 [0.9–1.7] (5) |

### aarch64 large

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 3,396.9 [2,674.0–4,746.7] (5) | 3,140.0 [2,562.5–4,761.8] (5) | 641.5 [464.3–1,272.2] (5) | 696.6 [479.0–1,256.8] (5) |
| idle pss | 117.4 [112.4–122.3] (5) | 145.4 [122.0–152.4] (5) | 116.7 [116.0–117.9] (5) | 120.2 [115.7–125.3] (5) |
| whole_run peak_rss | 263.9 [226.5–277.1] (5) | 267.8 [222.8–279.6] (5) | 258.3 [230.4–264.8] (5) | 261.5 [234.1–264.1] (5) |
| whole_run cpu_ms | 527,220.0 [384,720.0–541,760.0] (5) | 239,160.0 [177,920.0–258,300.0] (5) | 171,430.0 [131,290.0–180,790.0] (5) | 172,590.0 [131,530.0–182,530.0] (5) |
| schedule_add latency p99 | 12.0 [10.2–16.9] (5) | 11.8 [10.1–33.0] (5) | 2.3 [0.7–2.3] (5) | 2.7 [1.7–5.3] (5) |
| records_list latency p99 | 434.4 [318.0–444.9] (5) | 150.9 [113.4–159.1] (5) | 96.8 [77.1–102.1] (5) | 96.3 [76.6–100.3] (5) |

### aarch64 small-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 491.8 [367.9–655.7] (5) | 486.0 [362.9–590.1] (5) | 469.9 [347.6–867.5] (5) | 469.2 [346.5–764.3] (5) |
| idle pss | 109.8 [108.2–112.8] (5) | 108.2 [105.7–109.8] (5) | 108.0 [99.7–109.7] (5) | 109.2 [103.6–113.8] (5) |
| whole_run peak_rss | 211.8 [188.4–227.9] (5) | 217.5 [207.2–223.1] (5) | 214.0 [211.5–220.3] (5) | 219.0 [188.2–219.7] (5) |
| whole_run cpu_ms | 70,200.0 [48,970.0–80,610.0] (5) | 68,740.0 [49,630.0–75,430.0] (5) | 65,850.0 [47,920.0–70,990.0] (5) | 67,070.0 [48,310.0–73,210.0] (5) |
| schedule_add latency p99 | 7.9 [5.3–9.0] (5) | 7.8 [6.5–9.9] (5) | 2.1 [1.1–13.6] (5) | 3.3 [1.3–6.5] (5) |
| records_list latency p99 | 5.2 [3.4–5.8] (5) | 2.0 [1.4–2.2] (5) | 1.5 [0.9–1.6] (5) | 1.5 [0.9–1.8] (5) |

### aarch64 large-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| startup data_ready p50 | 4,379.8 [2,631.1–4,723.4] (3) | 2,579.5 [2,532.8–2,626.2] (2) | 904.4 [464.6–1,344.3] (2) | 496.5 [482.2–664.4] (3) |
| idle pss | 112.1 [101.3–115.1] (3) | 128.4 [124.4–132.4] (2) | 121.4 [118.8–124.1] (2) | 126.4 [112.7–127.1] (3) |
| whole_run peak_rss | 234.1 [216.0–240.6] (3) | 247.0 [241.7–252.2] (2) | 251.5 [251.4–251.7] (2) | 253.9 [239.2–254.9] (3) |
| whole_run cpu_ms | 625,840.0 [420,300.0–1,251,100.0] (3) | 233,385.0 [224,120.0–242,650.0] (2) | 155,080.0 [137,260.0–172,900.0] (2) | 134,720.0 [130,400.0–178,280.0] (3) |
| schedule_add latency p99 | 12.4 [11.5–16.0] (3) | 12.3 [12.1–12.4] (2) | 1.2 [0.9–1.5] (2) | 2.3 [1.5–5.3] (3) |
| records_list latency p99 | 1,553.2 [1,337.6–2,980.8] (3) | 1,155.8 [1,138.8–1,172.9] (2) | 105.5 [100.2–110.8] (2) | 91.3 [79.2–120.6] (3) |

### aarch64 large-rec

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| whole_run peak_rss | 292.8 [289.3–302.1] (5) | 439.6 [357.8–515.5] (5) | 310.8 [291.9–317.7] (5) | 314.4 [312.2–316.4] (5) |
| whole_run cpu_ms | 260,640.0 [234,690.0–277,650.0] (5) | 173,090.0 [153,820.0–183,300.0] (5) | 131,830.0 [120,460.0–137,520.0] (5) | 132,380.0 [120,080.0–138,490.0] (5) |
| recording start_delay p50 | 24.0 [14.2–28.3] (5) | 28.9 [20.4–34.2] (5) | 25.9 [17.5–28.1] (5) | 26.9 [15.5–29.3] (5) |
| recording start_delay max | 484.5 [23.1–549.7] (5) | 119.7 [50.9–372.1] (5) | 103.7 [90.9–263.7] (5) | 371.1 [88.2–563.7] (5) |
| recording stop_delay p50 | -5.4 [-7.6–-1.1] (5) | -6.0 [-6.3–-3.8] (5) | -5.9 [-7.5–-5.4] (5) | -7.1 [-8.3–-5.6] (5) |
| recording lost_packets max | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) |

### aarch64 large-rec-mem256m

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|


### aarch64 large-rec-writes

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| whole_run peak_rss | 295.0 [291.4–308.1] (4) | 522.6 [422.0–588.3] (4) | 308.4 [302.9–329.1] (5) | 315.7 [293.3–344.2] (5) |
| whole_run cpu_ms | 256,500.0 [240,200.0–285,420.0] (4) | 171,290.0 [159,640.0–186,470.0] (4) | 130,830.0 [121,910.0–141,140.0] (5) | 131,380.0 [121,800.0–141,080.0] (5) |
| recording start_delay p50 | 21.7 [14.2–32.6] (4) | 28.4 [18.9–42.4] (4) | 24.2 [15.2–29.2] (5) | 25.7 [16.3–32.3] (5) |
| recording start_delay max | 373.5 [181.9–911.1] (4) | 338.5 [28.6–626.4] (4) | 125.2 [82.9–241.7] (5) | 162.8 [45.1–710.8] (5) |
| recording stop_delay p50 | -5.1 [-7.3–0.8] (4) | -3.9 [-7.2–-2.5] (4) | -3.9 [-6.0–-1.9] (5) | -5.6 [-8.3–-3.6] (5) |
| recording lost_packets max | 0.0 [0.0–0.0] (4) | 0.0 [0.0–0.0] (4) | 0.0 [0.0–0.0] (5) | 0.0 [0.0–0.0] (5) |

### aarch64 syscalls

| 項目 | A | A' | B-wal | B-delete |
|---|---|---|---|---|
| idle pss | 121.2 [121.2–121.2] (1) | 151.5 [151.5–151.5] (1) | 115.8 [115.8–115.8] (1) | 117.3 [117.3–117.3] (1) |
| whole_run peak_rss | 222.5 [222.5–222.5] (1) | 253.8 [253.8–253.8] (1) | 221.6 [221.6–221.6] (1) | 222.8 [222.8–222.8] (1) |
| whole_run cpu_ms | 9,100.0 [9,100.0–9,100.0] (1) | 4,840.0 [4,840.0–4,840.0] (1) | 3,260.0 [3,260.0–3,260.0] (1) | 3,220.0 [3,220.0–3,220.0] (1) |
| schedule_add latency p99 | 6.6 [6.6–6.6] (1) | 10.5 [10.5–10.5] (1) | 1.7 [1.7–1.7] (1) | 2.5 [2.5–2.5] (1) |
| records_list latency p99 | 372.3 [372.3–372.3] (1) | 126.6 [126.6–126.6] (1) | 86.2 [86.2–86.2] (1) | 81.7 [81.7–81.7] (1) |
| schedule_add file_write_bytes | 32,535,785.0 [32,535,785.0–32,535,785.0] (1) | 32,529,905.0 [32,529,905.0–32,529,905.0] (1) | 828,120.0 [828,120.0–828,120.0] (1) | 1,789,824.0 [1,789,824.0–1,789,824.0] (1) |
| schedule_add syscall_fsync | 20.0 [20.0–20.0] (1) | 40.0 [40.0–40.0] (1) | 20.0 [20.0–20.0] (1) | 100.0 [100.0–100.0] (1) |

## 設定の計測（B のみ、各 1 回）


### x86_64 select

| 項目 | B-delete-16m | B-delete-1m | B-delete-4m | B-wal-16m | B-wal-1m | B-wal-4m |
|---|---|---|---|---|---|---|
| startup data_ready p50 | 961.7 | 914.2 | 950.4 | 944.6 | 915.9 | 898.5 |
| idle pss | 132.2 | 126.5 | 118.7 | 133.3 | 114.5 | 127.4 |
| whole_run peak_rss | 238.8 | 253.7 | 245.4 | 254.6 | 238.4 | 258.3 |
| whole_run cpu_ms | 64,480.0 | 60,210.0 | 61,840.0 | 62,010.0 | 63,540.0 | 62,820.0 |
| schedule_add latency p99 | 4.9 | 4.6 | 4.3 | 3.3 | 3.8 | 3.2 |
| records_list latency p99 | 139.8 | 135.3 | 139.7 | 139.9 | 137.1 | 139.1 |
| schedule_add file_write_bytes | 15,766,280.0 | 15,585,864.0 | 15,458,784.0 | 10,243,720.0 | 10,288,944.0 | 10,284,944.0 |
| schedule_add syscall_fsync | 1,000.0 | 1,000.0 | 1,000.0 | 206.0 | 206.0 | 206.0 |

### x86_64 select-rec

| 項目 | B-delete-16m | B-delete-1m | B-delete-4m | B-wal-16m | B-wal-1m | B-wal-4m |
|---|---|---|---|---|---|---|
| recording start_delay p50 | 45.3 | 38.5 | 42.2 | 40.1 | 36.9 | 39.4 |
| recording start_delay max | 254.7 | 102.2 | 236.6 | 147.3 | 52.0 | 180.8 |
| recording lost_packets max | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| schedule_add (recording) latency p99 | 116.1 | 105.7 | 276.7 | 223.1 | 67.2 | 83.5 |
| whole_run peak_rss | 323.4 | 321.4 | 353.7 | 319.9 | 309.1 | 322.0 |

### aarch64 select

| 項目 | B-delete-16m | B-delete-1m | B-delete-4m | B-wal-16m | B-wal-1m | B-wal-4m |
|---|---|---|---|---|---|---|
| startup data_ready p50 | 514.6 | 518.5 | 503.4 | 498.4 | 492.3 | 488.7 |
| idle pss | 129.5 | 120.9 | 122.7 | 126.5 | 114.3 | 117.5 |
| whole_run peak_rss | 230.8 | 254.5 | 247.5 | 252.6 | 217.1 | 233.8 |
| whole_run cpu_ms | 42,180.0 | 39,210.0 | 39,670.0 | 39,890.0 | 38,830.0 | 40,210.0 |
| schedule_add latency p99 | 3.3 | 3.3 | 3.7 | 0.7 | 0.6 | 0.8 |
| records_list latency p99 | 88.1 | 83.2 | 83.1 | 86.7 | 82.2 | 105.6 |
| schedule_add file_write_bytes | 15,262,016.0 | 15,155,456.0 | 15,364,544.0 | 10,136,672.0 | 9,971,848.0 | 10,049,840.0 |
| schedule_add syscall_fsync | 1,000.0 | 1,000.0 | 1,000.0 | 206.0 | 206.0 | 206.0 |

### aarch64 select-rec

| 項目 | B-delete-16m | B-delete-1m | B-delete-4m | B-wal-16m | B-wal-1m | B-wal-4m |
|---|---|---|---|---|---|---|
| recording start_delay p50 | 17.9 | 16.9 | 20.6 | 16.1 | 16.8 | 17.3 |
| recording start_delay max | 77.2 | 105.6 | 64.2 | 302.5 | 254.0 | 324.3 |
| recording lost_packets max | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| schedule_add (recording) latency p99 | 78.7 | 71.7 | 82.9 | 79.1 | 51.8 | 51.4 |
| whole_run peak_rss | 314.0 | 315.8 | 332.5 | 355.5 | 303.5 | 312.7 |

## summary.md のない計測（途中で失敗した回）

- 20261225T063926Z-A-prime-x86_64-large-rec-r4
- 20261225T065603Z-A-aarch64-large-mem256m-r1
- 20261225T065808Z-A-x86_64-large-mem256m-r3
- 20261225T070504Z-A-aarch64-large-mem256m-r4
- 20261225T071957Z-A-prime-aarch64-large-mem256m-r4
- 20261225T072053Z-B-wal-aarch64-large-mem256m-r1
- 20261225T072236Z-B-wal-aarch64-large-mem256m-r4
- 20261225T072610Z-A-aarch64-large-rec-mem256m-r1
- 20261225T072646Z-A-prime-aarch64-large-rec-mem256m-r1
- 20261225T072721Z-B-wal-aarch64-large-rec-mem256m-r1
- 20261225T072757Z-B-delete-aarch64-large-rec-mem256m-r1
- 20261225T072939Z-A-aarch64-large-rec-mem256m-r4
- 20261225T073017Z-A-prime-aarch64-large-rec-mem256m-r4
- 20261225T073053Z-B-wal-aarch64-large-rec-mem256m-r4
- 20261225T073105Z-B-delete-x86_64-large-mem256m-r3
- 20261225T073132Z-B-delete-aarch64-large-rec-mem256m-r4
- 20261225T073331Z-A-x86_64-large-rec-mem256m-r3
- 20261225T073407Z-A-prime-x86_64-large-rec-mem256m-r3
- 20261225T073408Z-A-prime-aarch64-large-mem256m-r3
- 20261225T073444Z-B-wal-x86_64-large-rec-mem256m-r3
- 20261225T073520Z-B-delete-x86_64-large-rec-mem256m-r3
- 20261225T073655Z-A-x86_64-large-rec-mem256m-r4
- 20261225T073732Z-A-prime-x86_64-large-rec-mem256m-r4
- 20261225T073809Z-B-wal-x86_64-large-rec-mem256m-r4
- 20261225T073847Z-B-delete-x86_64-large-rec-mem256m-r4
- 20261225T074032Z-A-x86_64-large-rec-mem256m-r2
- 20261225T074045Z-A-aarch64-large-rec-writes-r4
- 20261225T074107Z-A-prime-x86_64-large-rec-mem256m-r2
- 20261225T074200Z-B-delete-aarch64-large-mem256m-r3
- 20261225T074230Z-B-wal-x86_64-large-rec-mem256m-r2
- 20261225T074306Z-B-delete-x86_64-large-rec-mem256m-r2
- 20261225T074352Z-A-aarch64-large-rec-mem256m-r2
- 20261225T074427Z-A-prime-aarch64-large-rec-mem256m-r2
- 20261225T074431Z-A-aarch64-large-rec-mem256m-r3
- 20261225T074551Z-B-wal-aarch64-large-rec-mem256m-r2
- 20261225T074609Z-A-prime-aarch64-large-rec-mem256m-r3
- 20261225T074627Z-B-delete-aarch64-large-rec-mem256m-r2
- 20261225T074646Z-B-wal-aarch64-large-rec-mem256m-r3
- 20261225T074724Z-B-delete-aarch64-large-rec-mem256m-r3
- 20261225T080857Z-A-x86_64-large-rec-mem256m-r1
- 20261225T080905Z-A-prime-aarch64-large-mem256m-r5
- 20261225T080935Z-A-prime-x86_64-large-rec-mem256m-r1
- 20261225T081101Z-B-wal-x86_64-large-rec-mem256m-r1
- 20261225T081133Z-B-wal-aarch64-large-mem256m-r5
- 20261225T081139Z-B-delete-x86_64-large-rec-mem256m-r1
- 20261225T081250Z-A-x86_64-large-rec-mem256m-r5
- 20261225T081329Z-A-prime-x86_64-large-rec-mem256m-r5
- 20261225T081407Z-B-wal-x86_64-large-rec-mem256m-r5
- 20261225T081435Z-B-delete-aarch64-large-mem256m-r5
- 20261225T081446Z-B-delete-x86_64-large-rec-mem256m-r5
- 20261225T081632Z-A-aarch64-large-rec-mem256m-r5
- 20261225T081812Z-A-prime-aarch64-large-rec-mem256m-r5
- 20261225T081851Z-B-wal-aarch64-large-rec-mem256m-r5
- 20261225T081930Z-B-delete-aarch64-large-rec-mem256m-r5
- 20261225T082116Z-A-x86_64-large-rec-writes-r1
- 20261225T083535Z-A-prime-aarch64-large-rec-writes-r5
