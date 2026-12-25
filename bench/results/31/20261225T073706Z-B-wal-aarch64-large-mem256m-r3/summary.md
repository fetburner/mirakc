# B-wal (aarch64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:37:06+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27373568 | 27373568 | 27373568 | 1 |
| idle | cgroup_current | bytes | 234078208 | 234078208 | 234078208 | 1 |
| idle | pss | bytes | 124535808 | 124535808 | 124535808 | 1 |
| idle | rss | bytes | 126275584 | 126275584 | 126275584 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.404 | 0.404 | 0.404 | 1 |
| program_by_id | latency p50 | ms | 0.297 | 0.297 | 0.297 | 1 |
| program_by_id | latency p95 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | latency p99 | ms | 0.339 | 0.339 | 0.339 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389130 | 1389130 | 1389130 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3106.962 | 3106.962 | 3106.962 | 1 |
| programs_all | cpu_ms | ms | 55250 | 55250 | 55250 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.849 | 64.849 | 64.849 | 1 |
| programs_all | latency p50 | ms | 52.787 | 52.787 | 52.787 | 1 |
| programs_all | latency p95 | ms | 58.699 | 58.699 | 58.699 | 1 |
| programs_all | latency p99 | ms | 60.492 | 60.492 | 60.492 | 1 |
| programs_all | logical_write_bytes | bytes | 20531754272 | 20531754272 | 20531754272 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.842 | 18.842 | 18.842 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.441 | 1.441 | 1.441 | 1 |
| programs_by_service | latency p50 | ms | 1.024 | 1.024 | 1.024 | 1 |
| programs_by_service | latency p95 | ms | 1.217 | 1.217 | 1.217 | 1 |
| programs_by_service | latency p99 | ms | 1.266 | 1.266 | 1.266 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310964273 | 310964273 | 310964273 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 933.005 | 933.005 | 933.005 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.639 | 0.639 | 0.639 | 1 |
| record_by_id | latency p50 | ms | 0.422 | 0.422 | 0.422 | 1 |
| record_by_id | latency p95 | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | latency p99 | ms | 0.54 | 0.54 | 0.54 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473552 | 1473552 | 1473552 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2208.003 | 2208.003 | 2208.003 | 1 |
| records_list | cpu_ms | ms | 95580 | 95580 | 95580 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 101.538 | 101.538 | 101.538 | 1 |
| records_list | latency p50 | ms | 95.523 | 95.523 | 95.523 | 1 |
| records_list | latency p95 | ms | 99.586 | 99.586 | 99.586 | 1 |
| records_list | latency p99 | ms | 100.219 | 100.219 | 100.219 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 10.423 | 10.423 | 10.423 | 1 |
| schedule_add | cpu_ms | ms | 570 | 570 | 570 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 17.949 | 17.949 | 17.949 | 1 |
| schedule_add | latency p50 | ms | 0.941 | 0.941 | 0.941 | 1 |
| schedule_add | latency p95 | ms | 1.175 | 1.175 | 1.175 | 1 |
| schedule_add | latency p99 | ms | 1.523 | 1.523 | 1.523 | 1 |
| schedule_add | logical_write_bytes | bytes | 52523851 | 52523851 | 52523851 | 1 |
| schedule_add | physical_write_bytes | bytes | 61632512 | 61632512 | 61632512 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 936.221 | 936.221 | 936.221 | 1 |
| schedule_delete | cpu_ms | ms | 530 | 530 | 530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.397 | 5.397 | 5.397 | 1 |
| schedule_delete | latency p50 | ms | 0.842 | 0.842 | 0.842 | 1 |
| schedule_delete | latency p95 | ms | 1.041 | 1.041 | 1.041 | 1 |
| schedule_delete | latency p99 | ms | 1.293 | 1.293 | 1.293 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40575620 | 40575620 | 40575620 | 1 |
| schedule_delete | physical_write_bytes | bytes | 52289536 | 52289536 | 52289536 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1108.122 | 1108.122 | 1108.122 | 1 |
| schedules_list | cpu_ms | ms | 3220 | 3220 | 3220 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.118 | 4.118 | 4.118 | 1 |
| schedules_list | latency p50 | ms | 3.54 | 3.54 | 3.54 | 1 |
| schedules_list | latency p95 | ms | 3.671 | 3.671 | 3.671 | 1 |
| schedules_list | latency p99 | ms | 3.819 | 3.819 | 3.819 | 1 |
| schedules_list | logical_write_bytes | bytes | 1295385000 | 1295385000 | 1295385000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 278.787 | 278.787 | 278.787 | 1 |
| startup | data_ready max | ms | 1776.733 | 1776.733 | 1776.733 | 1 |
| startup | data_ready p50 | ms | 1344.308 | 1344.308 | 1344.308 | 1 |
| startup | http_ready max | ms | 490.391 | 490.391 | 490.391 | 1 |
| startup | http_ready p50 | ms | 59.721 | 59.721 | 59.721 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 172900 | 172900 | 172900 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 263942144 | 263942144 | 263942144 | 1 |
