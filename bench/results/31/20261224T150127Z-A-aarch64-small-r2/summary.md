# A (aarch64-small-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:01:27+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 19243 | 19243 | 19243 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167620608 | 167620608 | 167620608 | 1 |
| idle | pss | bytes | 112401408 | 112401408 | 112401408 | 1 |
| idle | rss | bytes | 114065408 | 114065408 | 114065408 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.456 | 0.456 | 0.456 | 1 |
| program_by_id | latency p50 | ms | 0.307 | 0.307 | 0.307 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.356 | 0.356 | 0.356 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3015.391 | 3015.391 | 3015.391 | 1 |
| programs_all | cpu_ms | ms | 58030 | 58030 | 58030 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.9 | 65.9 | 65.9 | 1 |
| programs_all | latency p50 | ms | 55.46 | 55.46 | 55.46 | 1 |
| programs_all | latency p95 | ms | 61.192 | 61.192 | 61.192 | 1 |
| programs_all | latency p99 | ms | 63.669 | 63.669 | 63.669 | 1 |
| programs_all | logical_write_bytes | bytes | 20531747800 | 20531747800 | 20531747800 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.975 | 17.975 | 17.975 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.41 | 1.41 | 1.41 | 1 |
| programs_by_service | latency p50 | ms | 1.138 | 1.138 | 1.138 | 1 |
| programs_by_service | latency p95 | ms | 1.294 | 1.294 | 1.294 | 1 |
| programs_by_service | latency p99 | ms | 1.346 | 1.346 | 1.346 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 867.373 | 867.373 | 867.373 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 2.541 | 2.541 | 2.541 | 1 |
| record_by_id | latency p50 | ms | 0.428 | 0.428 | 0.428 | 1 |
| record_by_id | latency p95 | ms | 0.484 | 0.484 | 0.484 | 1 |
| record_by_id | latency p99 | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477093 | 1477093 | 1477093 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2183.116 | 2183.116 | 2183.116 | 1 |
| records_list | cpu_ms | ms | 5250 | 5250 | 5250 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 6.456 | 6.456 | 6.456 | 1 |
| records_list | latency p50 | ms | 5.462 | 5.462 | 5.462 | 1 |
| records_list | latency p95 | ms | 5.776 | 5.776 | 5.776 | 1 |
| records_list | latency p99 | ms | 5.932 | 5.932 | 5.932 | 1 |
| records_list | logical_write_bytes | bytes | 129047672 | 129047672 | 129047672 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 181.454 | 181.454 | 181.454 | 1 |
| schedule_add | cpu_ms | ms | 2240 | 2240 | 2240 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.207 | 9.207 | 9.207 | 1 |
| schedule_add | latency p50 | ms | 4.084 | 4.084 | 4.084 | 1 |
| schedule_add | latency p95 | ms | 8.04 | 8.04 | 8.04 | 1 |
| schedule_add | latency p99 | ms | 8.728 | 8.728 | 8.728 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003154560 | 1003154560 | 1003154560 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003663360 | 1003663360 | 1003663360 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 208.854 | 208.854 | 208.854 | 1 |
| schedule_delete | cpu_ms | ms | 2310 | 2310 | 2310 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.322 | 10.322 | 10.322 | 1 |
| schedule_delete | latency p50 | ms | 3.989 | 3.989 | 3.989 | 1 |
| schedule_delete | latency p95 | ms | 8.005 | 8.005 | 8.005 | 1 |
| schedule_delete | latency p99 | ms | 8.681 | 8.681 | 8.681 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010278016 | 1010278016 | 1010278016 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012391936 | 1012391936 | 1012391936 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 227.105 | 227.105 | 227.105 | 1 |
| schedules_list | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.531 | 0.531 | 0.531 | 1 |
| schedules_list | latency p50 | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p95 | ms | 0.446 | 0.446 | 0.446 | 1 |
| schedules_list | latency p99 | ms | 0.483 | 0.483 | 0.483 | 1 |
| schedules_list | logical_write_bytes | bytes | 16677000 | 16677000 | 16677000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2381.493 | 2381.493 | 2381.493 | 1 |
| startup | data_ready max | ms | 1195.161 | 1195.161 | 1195.161 | 1 |
| startup | data_ready p50 | ms | 622.957 | 622.957 | 622.957 | 1 |
| startup | http_ready max | ms | 328.003 | 328.003 | 328.003 | 1 |
| startup | http_ready p50 | ms | 116.07 | 116.07 | 116.07 | 1 |
| whole_run | cgroup_peak | bytes | 285143040 | 285143040 | 285143040 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 76490 | 76490 | 76490 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226344960 | 226344960 | 226344960 | 1 |
