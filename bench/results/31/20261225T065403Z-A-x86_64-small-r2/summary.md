# A (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T06:54:03+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15320 | 15320 | 15320 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169979904 | 169979904 | 169979904 | 1 |
| idle | pss | bytes | 114809856 | 114809856 | 114809856 | 1 |
| idle | rss | bytes | 117293056 | 117293056 | 117293056 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.203 | 0.203 | 0.203 | 1 |
| program_by_id | latency p50 | ms | 0.105 | 0.105 | 0.105 | 1 |
| program_by_id | latency p95 | ms | 0.139 | 0.139 | 0.139 | 1 |
| program_by_id | latency p99 | ms | 0.159 | 0.159 | 0.159 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377243 | 1377243 | 1377243 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8353.307 | 8353.307 | 8353.307 | 1 |
| programs_all | cpu_ms | ms | 40400 | 40400 | 40400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 51.767 | 51.767 | 51.767 | 1 |
| programs_all | latency p50 | ms | 40.541 | 40.541 | 40.541 | 1 |
| programs_all | latency p95 | ms | 44.21 | 44.21 | 44.21 | 1 |
| programs_all | latency p99 | ms | 48.636 | 48.636 | 48.636 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869616 | 20531869616 | 20531869616 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.395 | 24.395 | 24.395 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.874 | 0.874 | 0.874 | 1 |
| programs_by_service | latency p50 | ms | 0.647 | 0.647 | 0.647 | 1 |
| programs_by_service | latency p95 | ms | 0.713 | 0.713 | 0.713 | 1 |
| programs_by_service | latency p99 | ms | 0.745 | 0.745 | 0.745 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310734458 | 310734458 | 310734458 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1510.952 | 1510.952 | 1510.952 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.265 | 0.265 | 0.265 | 1 |
| record_by_id | latency p50 | ms | 0.16 | 0.16 | 0.16 | 1 |
| record_by_id | latency p95 | ms | 0.199 | 0.199 | 0.199 | 1 |
| record_by_id | latency p99 | ms | 0.218 | 0.218 | 0.218 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485198 | 1485198 | 1485198 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5856.714 | 5856.714 | 5856.714 | 1 |
| records_list | cpu_ms | ms | 4540 | 4540 | 4540 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.518 | 5.518 | 5.518 | 1 |
| records_list | latency p50 | ms | 4.142 | 4.142 | 4.142 | 1 |
| records_list | latency p95 | ms | 4.642 | 4.642 | 4.642 | 1 |
| records_list | latency p99 | ms | 4.708 | 4.708 | 4.708 | 1 |
| records_list | logical_write_bytes | bytes | 129045192 | 129045192 | 129045192 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 243.108 | 243.108 | 243.108 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.396 | 8.396 | 8.396 | 1 |
| schedule_add | latency p50 | ms | 1.741 | 1.741 | 1.741 | 1 |
| schedule_add | latency p95 | ms | 7.889 | 7.889 | 7.889 | 1 |
| schedule_add | latency p99 | ms | 8.224 | 8.224 | 8.224 | 1 |
| schedule_add | logical_write_bytes | bytes | 1008436065 | 1008436065 | 1008436065 | 1 |
| schedule_add | physical_write_bytes | bytes | 1008930816 | 1008930816 | 1008930816 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 302.462 | 302.462 | 302.462 | 1 |
| schedule_delete | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.235 | 7.235 | 7.235 | 1 |
| schedule_delete | latency p50 | ms | 2.876 | 2.876 | 2.876 | 1 |
| schedule_delete | latency p95 | ms | 6.461 | 6.461 | 6.461 | 1 |
| schedule_delete | latency p99 | ms | 6.766 | 6.766 | 6.766 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1015175838 | 1015175838 | 1015175838 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1017253888 | 1017253888 | 1017253888 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 293.2 | 293.2 | 293.2 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.294 | 0.294 | 0.294 | 1 |
| schedules_list | latency p50 | ms | 0.139 | 0.139 | 0.139 | 1 |
| schedules_list | latency p95 | ms | 0.176 | 0.176 | 0.176 | 1 |
| schedules_list | latency p99 | ms | 0.193 | 0.193 | 0.193 | 1 |
| schedules_list | logical_write_bytes | bytes | 12662000 | 12662000 | 12662000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6351.44 | 6351.44 | 6351.44 | 1 |
| startup | data_ready max | ms | 415.487 | 415.487 | 415.487 | 1 |
| startup | data_ready p50 | ms | 404.442 | 404.442 | 404.442 | 1 |
| startup | http_ready max | ms | 51.681 | 51.681 | 51.681 | 1 |
| startup | http_ready p50 | ms | 47.068 | 47.068 | 47.068 | 1 |
| whole_run | cgroup_peak | bytes | 280965120 | 280965120 | 280965120 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 53660 | 53660 | 53660 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 222609408 | 222609408 | 222609408 | 1 |
