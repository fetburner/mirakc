# B-wal (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:56:44+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27320320 | 27320320 | 27320320 | 1 |
| idle | cgroup_current | bytes | 231968768 | 231968768 | 231968768 | 1 |
| idle | pss | bytes | 122310656 | 122310656 | 122310656 | 1 |
| idle | rss | bytes | 124805120 | 124805120 | 124805120 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| program_by_id | latency p50 | ms | 0.176 | 0.176 | 0.176 | 1 |
| program_by_id | latency p95 | ms | 0.237 | 0.237 | 0.237 | 1 |
| program_by_id | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383585 | 1383585 | 1383585 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4924.44 | 4924.44 | 4924.44 | 1 |
| programs_all | cpu_ms | ms | 57190 | 57190 | 57190 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 94.874 | 94.874 | 94.874 | 1 |
| programs_all | latency p50 | ms | 50.645 | 50.645 | 50.645 | 1 |
| programs_all | latency p95 | ms | 68.841 | 68.841 | 68.841 | 1 |
| programs_all | latency p99 | ms | 71.824 | 71.824 | 71.824 | 1 |
| programs_all | logical_write_bytes | bytes | 20531819632 | 20531819632 | 20531819632 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.576 | 17.576 | 17.576 | 1 |
| programs_by_service | cpu_ms | ms | 630 | 630 | 630 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.074 | 1.074 | 1.074 | 1 |
| programs_by_service | latency p50 | ms | 0.782 | 0.782 | 0.782 | 1 |
| programs_by_service | latency p95 | ms | 0.896 | 0.896 | 0.896 | 1 |
| programs_by_service | latency p99 | ms | 0.945 | 0.945 | 0.945 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310987313 | 310987313 | 310987313 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1245.093 | 1245.093 | 1245.093 | 1 |
| record_by_id | cpu_ms | ms | 180 | 180 | 180 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 38.53 | 38.53 | 38.53 | 1 |
| record_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| record_by_id | latency p95 | ms | 0.476 | 0.476 | 0.476 | 1 |
| record_by_id | latency p99 | ms | 0.575 | 0.575 | 0.575 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474083 | 1474083 | 1474083 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2346.789 | 2346.789 | 2346.789 | 1 |
| records_list | cpu_ms | ms | 118460 | 118460 | 118460 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 584.315 | 584.315 | 584.315 | 1 |
| records_list | latency p50 | ms | 125.926 | 125.926 | 125.926 | 1 |
| records_list | latency p95 | ms | 139.122 | 139.122 | 139.122 | 1 |
| records_list | latency p99 | ms | 161.519 | 161.519 | 161.519 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 7.901 | 7.901 | 7.901 | 1 |
| schedule_add | cpu_ms | ms | 380 | 380 | 380 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.744 | 3.744 | 3.744 | 1 |
| schedule_add | latency p50 | ms | 0.643 | 0.643 | 0.643 | 1 |
| schedule_add | latency p95 | ms | 0.806 | 0.806 | 0.806 | 1 |
| schedule_add | latency p99 | ms | 2.695 | 2.695 | 2.695 | 1 |
| schedule_add | logical_write_bytes | bytes | 52370837 | 52370837 | 52370837 | 1 |
| schedule_add | physical_write_bytes | bytes | 66838528 | 66838528 | 66838528 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1457.774 | 1457.774 | 1457.774 | 1 |
| schedule_delete | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.929 | 6.929 | 6.929 | 1 |
| schedule_delete | latency p50 | ms | 0.56 | 0.56 | 0.56 | 1 |
| schedule_delete | latency p95 | ms | 0.655 | 0.655 | 0.655 | 1 |
| schedule_delete | latency p99 | ms | 2.138 | 2.138 | 2.138 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40534100 | 40534100 | 40534100 | 1 |
| schedule_delete | physical_write_bytes | bytes | 58933248 | 58933248 | 58933248 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1670.788 | 1670.788 | 1670.788 | 1 |
| schedules_list | cpu_ms | ms | 2550 | 2550 | 2550 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.297 | 3.297 | 3.297 | 1 |
| schedules_list | latency p50 | ms | 2.82 | 2.82 | 2.82 | 1 |
| schedules_list | latency p95 | ms | 2.894 | 2.894 | 2.894 | 1 |
| schedules_list | latency p99 | ms | 2.943 | 2.943 | 2.943 | 1 |
| schedules_list | logical_write_bytes | bytes | 1295385000 | 1295385000 | 1295385000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 352.704 | 352.704 | 352.704 | 1 |
| startup | data_ready max | ms | 767.887 | 767.887 | 767.887 | 1 |
| startup | data_ready p50 | ms | 739.076 | 739.076 | 739.076 | 1 |
| startup | http_ready max | ms | 99.321 | 99.321 | 99.321 | 1 |
| startup | http_ready p50 | ms | 67 | 67 | 67 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 198570 | 198570 | 198570 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 268111872 | 268111872 | 268111872 | 1 |
