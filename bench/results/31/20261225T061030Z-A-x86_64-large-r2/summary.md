# A (x86_64-large-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:10:30+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1603728 | 1603728 | 1603728 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 267423744 | 267423744 | 267423744 | 1 |
| idle | pss | bytes | 125232128 | 125232128 | 125232128 | 1 |
| idle | rss | bytes | 127729664 | 127729664 | 127729664 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 3.871 | 3.871 | 3.871 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.133 | 0.133 | 0.133 | 1 |
| program_by_id | latency p99 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388721 | 1388721 | 1388721 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8055.416 | 8055.416 | 8055.416 | 1 |
| programs_all | cpu_ms | ms | 43860 | 43860 | 43860 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 57.886 | 57.886 | 57.886 | 1 |
| programs_all | latency p50 | ms | 43.721 | 43.721 | 43.721 | 1 |
| programs_all | latency p95 | ms | 49.636 | 49.636 | 49.636 | 1 |
| programs_all | latency p99 | ms | 52.805 | 52.805 | 52.805 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871288 | 20531871288 | 20531871288 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.385 | 22.385 | 22.385 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.854 | 1.854 | 1.854 | 1 |
| programs_by_service | latency p50 | ms | 0.704 | 0.704 | 0.704 | 1 |
| programs_by_service | latency p95 | ms | 0.766 | 0.766 | 0.766 | 1 |
| programs_by_service | latency p99 | ms | 0.795 | 0.795 | 0.795 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310988540 | 310988540 | 310988540 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1391.68 | 1391.68 | 1391.68 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| record_by_id | latency p50 | ms | 0.167 | 0.167 | 0.167 | 1 |
| record_by_id | latency p95 | ms | 0.204 | 0.204 | 0.204 | 1 |
| record_by_id | latency p99 | ms | 0.227 | 0.227 | 0.227 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473334 | 1473334 | 1473334 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5512.126 | 5512.126 | 5512.126 | 1 |
| records_list | cpu_ms | ms | 377940 | 377940 | 377940 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 429.922 | 429.922 | 429.922 | 1 |
| records_list | latency p50 | ms | 334.327 | 334.327 | 334.327 | 1 |
| records_list | latency p95 | ms | 382.917 | 382.917 | 382.917 | 1 |
| records_list | latency p99 | ms | 396.783 | 396.783 | 396.783 | 1 |
| records_list | logical_write_bytes | bytes | 12853385392 | 12853385392 | 12853385392 | 1 |
| records_list | physical_write_bytes | bytes | 30236672 | 30236672 | 30236672 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 3.045 | 3.045 | 3.045 | 1 |
| schedule_add | cpu_ms | ms | 3030 | 3030 | 3030 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 15.714 | 15.714 | 15.714 | 1 |
| schedule_add | latency p50 | ms | 11.628 | 11.628 | 11.628 | 1 |
| schedule_add | latency p95 | ms | 14.923 | 14.923 | 14.923 | 1 |
| schedule_add | latency p99 | ms | 15.273 | 15.273 | 15.273 | 1 |
| schedule_add | logical_write_bytes | bytes | 2575501783 | 2575501783 | 2575501783 | 1 |
| schedule_add | physical_write_bytes | bytes | 2576007168 | 2576007168 | 2576007168 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 94.577 | 94.577 | 94.577 | 1 |
| schedule_delete | cpu_ms | ms | 3210 | 3210 | 3210 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 14.946 | 14.946 | 14.946 | 1 |
| schedule_delete | latency p50 | ms | 10.593 | 10.593 | 10.593 | 1 |
| schedule_delete | latency p95 | ms | 14.071 | 14.071 | 14.071 | 1 |
| schedule_delete | latency p99 | ms | 14.576 | 14.576 | 14.576 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2740535807 | 2740535807 | 2740535807 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2742620160 | 2742620160 | 2742620160 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 96.552 | 96.552 | 96.552 | 1 |
| schedules_list | cpu_ms | ms | 2640 | 2640 | 2640 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.793 | 3.793 | 3.793 | 1 |
| schedules_list | latency p50 | ms | 2.906 | 2.906 | 2.906 | 1 |
| schedules_list | latency p95 | ms | 2.942 | 2.942 | 2.942 | 1 |
| schedules_list | latency p99 | ms | 2.978 | 2.978 | 2.978 | 1 |
| schedules_list | logical_write_bytes | bytes | 1283493000 | 1283493000 | 1283493000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 340.784 | 340.784 | 340.784 | 1 |
| startup | data_ready max | ms | 2075.646 | 2075.646 | 2075.646 | 1 |
| startup | data_ready p50 | ms | 2036.917 | 2036.917 | 2036.917 | 1 |
| startup | http_ready max | ms | 54.548 | 54.548 | 54.548 | 1 |
| startup | http_ready p50 | ms | 47.459 | 47.459 | 47.459 | 1 |
| whole_run | cgroup_peak | bytes | 407949312 | 407949312 | 407949312 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 477970 | 477970 | 477970 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 233783296 | 233783296 | 233783296 | 1 |
