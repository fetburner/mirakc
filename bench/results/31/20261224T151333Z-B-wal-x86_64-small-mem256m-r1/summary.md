# B-wal (x86_64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:13:33+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2899968 | 2899968 | 2899968 | 1 |
| idle | cgroup_current | bytes | 173264896 | 173264896 | 173264896 | 1 |
| idle | pss | bytes | 117821440 | 117821440 | 117821440 | 1 |
| idle | rss | bytes | 120381440 | 120381440 | 120381440 | 1 |
| program_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.349 | 0.349 | 0.349 | 1 |
| program_by_id | latency p50 | ms | 0.19 | 0.19 | 0.19 | 1 |
| program_by_id | latency p95 | ms | 0.259 | 0.259 | 0.259 | 1 |
| program_by_id | latency p99 | ms | 0.281 | 0.281 | 0.281 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4589.673 | 4589.673 | 4589.673 | 1 |
| programs_all | cpu_ms | ms | 63840 | 63840 | 63840 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 96.654 | 96.654 | 96.654 | 1 |
| programs_all | latency p50 | ms | 64.438 | 64.438 | 64.438 | 1 |
| programs_all | latency p95 | ms | 69.842 | 69.842 | 69.842 | 1 |
| programs_all | latency p99 | ms | 74.917 | 74.917 | 74.917 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865576 | 20531865576 | 20531865576 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.394 | 15.394 | 15.394 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.405 | 5.405 | 5.405 | 1 |
| programs_by_service | latency p50 | ms | 0.995 | 0.995 | 0.995 | 1 |
| programs_by_service | latency p95 | ms | 1.129 | 1.129 | 1.129 | 1 |
| programs_by_service | latency p99 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 973.797 | 973.797 | 973.797 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.41 | 0.41 | 0.41 | 1 |
| record_by_id | latency p50 | ms | 0.304 | 0.304 | 0.304 | 1 |
| record_by_id | latency p95 | ms | 0.338 | 0.338 | 0.338 | 1 |
| record_by_id | latency p99 | ms | 0.354 | 0.354 | 0.354 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477101 | 1477101 | 1477101 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3113.097 | 3113.097 | 3113.097 | 1 |
| records_list | cpu_ms | ms | 1190 | 1190 | 1190 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.219 | 2.219 | 2.219 | 1 |
| records_list | latency p50 | ms | 1.374 | 1.374 | 1.374 | 1 |
| records_list | latency p95 | ms | 1.503 | 1.503 | 1.503 | 1 |
| records_list | latency p99 | ms | 1.582 | 1.582 | 1.582 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 714.96 | 714.96 | 714.96 | 1 |
| schedule_add | cpu_ms | ms | 390 | 390 | 390 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.589 | 3.589 | 3.589 | 1 |
| schedule_add | latency p50 | ms | 0.733 | 0.733 | 0.733 | 1 |
| schedule_add | latency p95 | ms | 0.882 | 0.882 | 0.882 | 1 |
| schedule_add | latency p99 | ms | 1.385 | 1.385 | 1.385 | 1 |
| schedule_add | logical_write_bytes | bytes | 46773997 | 46773997 | 46773997 | 1 |
| schedule_add | physical_write_bytes | bytes | 49319936 | 49319936 | 49319936 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1299.918 | 1299.918 | 1299.918 | 1 |
| schedule_delete | cpu_ms | ms | 370 | 370 | 370 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.469 | 3.469 | 3.469 | 1 |
| schedule_delete | latency p50 | ms | 0.62 | 0.62 | 0.62 | 1 |
| schedule_delete | latency p95 | ms | 0.779 | 0.779 | 0.779 | 1 |
| schedule_delete | latency p99 | ms | 1.107 | 1.107 | 1.107 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39736756 | 39736756 | 39736756 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44044288 | 44044288 | 44044288 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1538.416 | 1538.416 | 1538.416 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| schedules_list | latency p50 | ms | 0.215 | 0.215 | 0.215 | 1 |
| schedules_list | latency p95 | ms | 0.248 | 0.248 | 0.248 | 1 |
| schedules_list | latency p99 | ms | 0.269 | 0.269 | 0.269 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4240.52 | 4240.52 | 4240.52 | 1 |
| startup | data_ready max | ms | 567.88 | 567.88 | 567.88 | 1 |
| startup | data_ready p50 | ms | 545.436 | 545.436 | 545.436 | 1 |
| startup | http_ready max | ms | 68.736 | 68.736 | 68.736 | 1 |
| startup | http_ready p50 | ms | 64.722 | 64.722 | 64.722 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 74400 | 74400 | 74400 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 239591424 | 239591424 | 239591424 | 1 |
