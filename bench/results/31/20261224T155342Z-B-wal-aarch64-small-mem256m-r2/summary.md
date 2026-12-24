# B-wal (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:53:42+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 168693760 | 168693760 | 168693760 | 1 |
| idle | pss | bytes | 113476608 | 113476608 | 113476608 | 1 |
| idle | rss | bytes | 115212288 | 115212288 | 115212288 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.504 | 0.504 | 0.504 | 1 |
| program_by_id | latency p50 | ms | 0.306 | 0.306 | 0.306 | 1 |
| program_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | latency p99 | ms | 0.353 | 0.353 | 0.353 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385868 | 1385868 | 1385868 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3026.042 | 3026.042 | 3026.042 | 1 |
| programs_all | cpu_ms | ms | 57970 | 57970 | 57970 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.361 | 70.361 | 70.361 | 1 |
| programs_all | latency p50 | ms | 55.021 | 55.021 | 55.021 | 1 |
| programs_all | latency p95 | ms | 62.86 | 62.86 | 62.86 | 1 |
| programs_all | latency p99 | ms | 65.655 | 65.655 | 65.655 | 1 |
| programs_all | logical_write_bytes | bytes | 20531745848 | 20531745848 | 20531745848 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.066 | 18.066 | 18.066 | 1 |
| programs_by_service | cpu_ms | ms | 950 | 950 | 950 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.492 | 1.492 | 1.492 | 1 |
| programs_by_service | latency p50 | ms | 1.182 | 1.182 | 1.182 | 1 |
| programs_by_service | latency p95 | ms | 1.368 | 1.368 | 1.368 | 1 |
| programs_by_service | latency p99 | ms | 1.419 | 1.419 | 1.419 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311216816 | 311216816 | 311216816 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 842.537 | 842.537 | 842.537 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.043 | 1.043 | 1.043 | 1 |
| record_by_id | latency p50 | ms | 0.421 | 0.421 | 0.421 | 1 |
| record_by_id | latency p95 | ms | 0.503 | 0.503 | 0.503 | 1 |
| record_by_id | latency p99 | ms | 0.531 | 0.531 | 0.531 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477959 | 1477959 | 1477959 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2200.307 | 2200.307 | 2200.307 | 1 |
| records_list | cpu_ms | ms | 1190 | 1190 | 1190 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.584 | 1.584 | 1.584 | 1 |
| records_list | latency p50 | ms | 1.404 | 1.404 | 1.404 | 1 |
| records_list | latency p95 | ms | 1.485 | 1.485 | 1.485 | 1 |
| records_list | latency p99 | ms | 1.527 | 1.527 | 1.527 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 702.397 | 702.397 | 702.397 | 1 |
| schedule_add | cpu_ms | ms | 570 | 570 | 570 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.728 | 5.728 | 5.728 | 1 |
| schedule_add | latency p50 | ms | 0.961 | 0.961 | 0.961 | 1 |
| schedule_add | latency p95 | ms | 1.164 | 1.164 | 1.164 | 1 |
| schedule_add | latency p99 | ms | 1.72 | 1.72 | 1.72 | 1 |
| schedule_add | logical_write_bytes | bytes | 46682312 | 46682312 | 46682312 | 1 |
| schedule_add | physical_write_bytes | bytes | 49246208 | 49246208 | 49246208 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 956.706 | 956.706 | 956.706 | 1 |
| schedule_delete | cpu_ms | ms | 500 | 500 | 500 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.819 | 4.819 | 4.819 | 1 |
| schedule_delete | latency p50 | ms | 0.831 | 0.831 | 0.831 | 1 |
| schedule_delete | latency p95 | ms | 1.002 | 1.002 | 1.002 | 1 |
| schedule_delete | latency p99 | ms | 1.296 | 1.296 | 1.296 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39869188 | 39869188 | 39869188 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44187648 | 44187648 | 44187648 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1140.789 | 1140.789 | 1140.789 | 1 |
| schedules_list | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.57 | 0.57 | 0.57 | 1 |
| schedules_list | latency p50 | ms | 0.399 | 0.399 | 0.399 | 1 |
| schedules_list | latency p95 | ms | 0.433 | 0.433 | 0.433 | 1 |
| schedules_list | latency p99 | ms | 0.456 | 0.456 | 0.456 | 1 |
| schedules_list | logical_write_bytes | bytes | 14304000 | 14304000 | 14304000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2362.857 | 2362.857 | 2362.857 | 1 |
| startup | data_ready max | ms | 1319.941 | 1319.941 | 1319.941 | 1 |
| startup | data_ready p50 | ms | 863.754 | 863.754 | 863.754 | 1 |
| startup | http_ready max | ms | 529.963 | 529.963 | 529.963 | 1 |
| startup | http_ready p50 | ms | 196.965 | 196.965 | 196.965 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 68310 | 68310 | 68310 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226091008 | 226091008 | 226091008 | 1 |
