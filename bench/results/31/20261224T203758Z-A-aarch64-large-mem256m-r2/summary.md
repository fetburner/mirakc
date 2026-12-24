# A (aarch64-large-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:37:58+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1615694 | 1615694 | 1615694 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241070080 | 241070080 | 241070080 | 1 |
| idle | pss | bytes | 121142272 | 121142272 | 121142272 | 1 |
| idle | rss | bytes | 122818560 | 122818560 | 122818560 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.254 | 1.254 | 1.254 | 1 |
| program_by_id | latency p50 | ms | 0.304 | 0.304 | 0.304 | 1 |
| program_by_id | latency p95 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | latency p99 | ms | 0.356 | 0.356 | 0.356 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3052.644 | 3052.644 | 3052.644 | 1 |
| programs_all | cpu_ms | ms | 57120 | 57120 | 57120 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.705 | 81.705 | 81.705 | 1 |
| programs_all | latency p50 | ms | 53.546 | 53.546 | 53.546 | 1 |
| programs_all | latency p95 | ms | 61.193 | 61.193 | 61.193 | 1 |
| programs_all | latency p99 | ms | 64.94 | 64.94 | 64.94 | 1 |
| programs_all | logical_write_bytes | bytes | 20531722440 | 20531722440 | 20531722440 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.437 | 18.437 | 18.437 | 1 |
| programs_by_service | cpu_ms | ms | 950 | 950 | 950 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.43 | 1.43 | 1.43 | 1 |
| programs_by_service | latency p50 | ms | 1.151 | 1.151 | 1.151 | 1 |
| programs_by_service | latency p95 | ms | 1.296 | 1.296 | 1.296 | 1 |
| programs_by_service | latency p99 | ms | 1.343 | 1.343 | 1.343 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 852.084 | 852.084 | 852.084 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.7 | 1.7 | 1.7 | 1 |
| record_by_id | latency p50 | ms | 0.44 | 0.44 | 0.44 | 1 |
| record_by_id | latency p95 | ms | 0.661 | 0.661 | 0.661 | 1 |
| record_by_id | latency p99 | ms | 0.714 | 0.714 | 0.714 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474304 | 1474304 | 1474304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2020.608 | 2020.608 | 2020.608 | 1 |
| records_list | cpu_ms | ms | 531010 | 531010 | 531010 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1991.302 | 1991.302 | 1991.302 | 1 |
| records_list | latency p50 | ms | 1095.029 | 1095.029 | 1095.029 | 1 |
| records_list | latency p95 | ms | 1673.832 | 1673.832 | 1673.832 | 1 |
| records_list | latency p99 | ms | 1779.764 | 1779.764 | 1779.764 | 1 |
| records_list | logical_write_bytes | bytes | 12853755576 | 12853755576 | 12853755576 | 1 |
| records_list | physical_write_bytes | bytes | 30900224 | 30900224 | 30900224 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.931 | 0.931 | 0.931 | 1 |
| schedule_add | cpu_ms | ms | 5300 | 5300 | 5300 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 30.727 | 30.727 | 30.727 | 1 |
| schedule_add | latency p50 | ms | 12.757 | 12.757 | 12.757 | 1 |
| schedule_add | latency p95 | ms | 16.285 | 16.285 | 16.285 | 1 |
| schedule_add | latency p99 | ms | 18.374 | 18.374 | 18.374 | 1 |
| schedule_add | logical_write_bytes | bytes | 2605782707 | 2605782707 | 2605782707 | 1 |
| schedule_add | physical_write_bytes | bytes | 2606276608 | 2606276608 | 2606276608 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 79.855 | 79.855 | 79.855 | 1 |
| schedule_delete | cpu_ms | ms | 5530 | 5530 | 5530 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 22.527 | 22.527 | 22.527 | 1 |
| schedule_delete | latency p50 | ms | 11.882 | 11.882 | 11.882 | 1 |
| schedule_delete | latency p95 | ms | 15.995 | 15.995 | 15.995 | 1 |
| schedule_delete | latency p99 | ms | 16.681 | 16.681 | 16.681 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2772701560 | 2772701560 | 2772701560 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2774781952 | 2774781952 | 2774781952 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 83.97 | 83.97 | 83.97 | 1 |
| schedules_list | cpu_ms | ms | 4370 | 4370 | 4370 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 7.173 | 7.173 | 7.173 | 1 |
| schedules_list | latency p50 | ms | 4.684 | 4.684 | 4.684 | 1 |
| schedules_list | latency p95 | ms | 5.97 | 5.97 | 5.97 | 1 |
| schedules_list | latency p99 | ms | 6.54 | 6.54 | 6.54 | 1 |
| schedules_list | logical_write_bytes | bytes | 1296369000 | 1296369000 | 1296369000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 206.553 | 206.553 | 206.553 | 1 |
| startup | data_ready max | ms | 5120.076 | 5120.076 | 5120.076 | 1 |
| startup | data_ready p50 | ms | 5072.928 | 5072.928 | 5072.928 | 1 |
| startup | http_ready max | ms | 250.422 | 250.422 | 250.422 | 1 |
| startup | http_ready p50 | ms | 56.167 | 56.167 | 56.167 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 290 | 290 | 290 | 1 |
| whole_run | cpu_ms | ms | 669010 | 669010 | 669010 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 258719744 | 258719744 | 258719744 | 1 |
