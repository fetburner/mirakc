# A (aarch64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:10:43+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1600719 | 1600719 | 1600719 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 240197632 | 240197632 | 240197632 | 1 |
| idle | pss | bytes | 126401536 | 126401536 | 126401536 | 1 |
| idle | rss | bytes | 128077824 | 128077824 | 128077824 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.305 | 1.305 | 1.305 | 1 |
| program_by_id | latency p50 | ms | 0.302 | 0.302 | 0.302 | 1 |
| program_by_id | latency p95 | ms | 0.335 | 0.335 | 0.335 | 1 |
| program_by_id | latency p99 | ms | 0.351 | 0.351 | 0.351 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380022 | 1380022 | 1380022 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3034.436 | 3034.436 | 3034.436 | 1 |
| programs_all | cpu_ms | ms | 57470 | 57470 | 57470 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.476 | 75.476 | 75.476 | 1 |
| programs_all | latency p50 | ms | 54.204 | 54.204 | 54.204 | 1 |
| programs_all | latency p95 | ms | 65.892 | 65.892 | 65.892 | 1 |
| programs_all | latency p99 | ms | 68.296 | 68.296 | 68.296 | 1 |
| programs_all | logical_write_bytes | bytes | 20531729344 | 20531729344 | 20531729344 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.113 | 18.113 | 18.113 | 1 |
| programs_by_service | cpu_ms | ms | 990 | 990 | 990 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.555 | 1.555 | 1.555 | 1 |
| programs_by_service | latency p50 | ms | 1.102 | 1.102 | 1.102 | 1 |
| programs_by_service | latency p95 | ms | 1.451 | 1.451 | 1.451 | 1 |
| programs_by_service | latency p99 | ms | 1.507 | 1.507 | 1.507 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311095484 | 311095484 | 311095484 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 821.178 | 821.178 | 821.178 | 1 |
| record_by_id | cpu_ms | ms | 290 | 290 | 290 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.957 | 1.957 | 1.957 | 1 |
| record_by_id | latency p50 | ms | 0.593 | 0.593 | 0.593 | 1 |
| record_by_id | latency p95 | ms | 0.717 | 0.717 | 0.717 | 1 |
| record_by_id | latency p99 | ms | 0.759 | 0.759 | 0.759 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474138 | 1474138 | 1474138 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1633.734 | 1633.734 | 1633.734 | 1 |
| records_list | cpu_ms | ms | 579680 | 579680 | 579680 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1908.702 | 1908.702 | 1908.702 | 1 |
| records_list | latency p50 | ms | 1429.111 | 1429.111 | 1429.111 | 1 |
| records_list | latency p95 | ms | 1569.724 | 1569.724 | 1569.724 | 1 |
| records_list | latency p99 | ms | 1653.032 | 1653.032 | 1653.032 | 1 |
| records_list | logical_write_bytes | bytes | 12853819992 | 12853819992 | 12853819992 | 1 |
| records_list | physical_write_bytes | bytes | 30908416 | 30908416 | 30908416 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.775 | 0.775 | 0.775 | 1 |
| schedule_add | cpu_ms | ms | 5650 | 5650 | 5650 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 17.285 | 17.285 | 17.285 | 1 |
| schedule_add | latency p50 | ms | 12.867 | 12.867 | 12.867 | 1 |
| schedule_add | latency p95 | ms | 15.986 | 15.986 | 15.986 | 1 |
| schedule_add | latency p99 | ms | 16.881 | 16.881 | 16.881 | 1 |
| schedule_add | logical_write_bytes | bytes | 2579054319 | 2579054319 | 2579054319 | 1 |
| schedule_add | physical_write_bytes | bytes | 2579554304 | 2579554304 | 2579554304 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 79.146 | 79.146 | 79.146 | 1 |
| schedule_delete | cpu_ms | ms | 6020 | 6020 | 6020 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 17.668 | 17.668 | 17.668 | 1 |
| schedule_delete | latency p50 | ms | 12.019 | 12.019 | 12.019 | 1 |
| schedule_delete | latency p95 | ms | 16.033 | 16.033 | 16.033 | 1 |
| schedule_delete | latency p99 | ms | 16.962 | 16.962 | 16.962 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2744026334 | 2744026334 | 2744026334 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2746105856 | 2746105856 | 2746105856 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 81.817 | 81.817 | 81.817 | 1 |
| schedules_list | cpu_ms | ms | 5140 | 5140 | 5140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.387 | 6.387 | 6.387 | 1 |
| schedules_list | latency p50 | ms | 5.514 | 5.514 | 5.514 | 1 |
| schedules_list | latency p95 | ms | 5.744 | 5.744 | 5.744 | 1 |
| schedules_list | latency p99 | ms | 5.932 | 5.932 | 5.932 | 1 |
| schedules_list | logical_write_bytes | bytes | 1281376000 | 1281376000 | 1281376000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 179.421 | 179.421 | 179.421 | 1 |
| startup | data_ready max | ms | 4950.681 | 4950.681 | 4950.681 | 1 |
| startup | data_ready p50 | ms | 4572.7 | 4572.7 | 4572.7 | 1 |
| startup | http_ready max | ms | 133.466 | 133.466 | 133.466 | 1 |
| startup | http_ready p50 | ms | 55.29 | 55.29 | 55.29 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 721850 | 721850 | 721850 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 255553536 | 255553536 | 255553536 | 1 |
