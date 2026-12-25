# A (x86_64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:14:56+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1624379 | 1624379 | 1624379 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 239247360 | 239247360 | 239247360 | 1 |
| idle | pss | bytes | 126445568 | 126445568 | 126445568 | 1 |
| idle | rss | bytes | 128868352 | 128868352 | 128868352 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.326 | 4.326 | 4.326 | 1 |
| program_by_id | latency p50 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | latency p95 | ms | 0.234 | 0.234 | 0.234 | 1 |
| program_by_id | latency p99 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388216 | 1388216 | 1388216 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5363.02 | 5363.02 | 5363.02 | 1 |
| programs_all | cpu_ms | ms | 70340 | 70340 | 70340 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 88.271 | 88.271 | 88.271 | 1 |
| programs_all | latency p50 | ms | 69.154 | 69.154 | 69.154 | 1 |
| programs_all | latency p95 | ms | 81.485 | 81.485 | 81.485 | 1 |
| programs_all | latency p99 | ms | 83.259 | 83.259 | 83.259 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869488 | 20531869488 | 20531869488 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.938 | 13.938 | 13.938 | 1 |
| programs_by_service | cpu_ms | ms | 920 | 920 | 920 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.183 | 3.183 | 3.183 | 1 |
| programs_by_service | latency p50 | ms | 1.115 | 1.115 | 1.115 | 1 |
| programs_by_service | latency p95 | ms | 1.278 | 1.278 | 1.278 | 1 |
| programs_by_service | latency p99 | ms | 1.312 | 1.312 | 1.312 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310905764 | 310905764 | 310905764 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 877.474 | 877.474 | 877.474 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.434 | 1.434 | 1.434 | 1 |
| record_by_id | latency p50 | ms | 0.28 | 0.28 | 0.28 | 1 |
| record_by_id | latency p95 | ms | 0.571 | 0.571 | 0.571 | 1 |
| record_by_id | latency p99 | ms | 0.647 | 0.647 | 0.647 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473825 | 1473825 | 1473825 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2932.318 | 2932.318 | 2932.318 | 1 |
| records_list | cpu_ms | ms | 718940 | 718940 | 718940 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2204.409 | 2204.409 | 2204.409 | 1 |
| records_list | latency p50 | ms | 2041.745 | 2041.745 | 2041.745 | 1 |
| records_list | latency p95 | ms | 2110.489 | 2110.489 | 2110.489 | 1 |
| records_list | latency p99 | ms | 2150.061 | 2150.061 | 2150.061 | 1 |
| records_list | logical_write_bytes | bytes | 12853796864 | 12853796864 | 12853796864 | 1 |
| records_list | physical_write_bytes | bytes | 30793728 | 30793728 | 30793728 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.496 | 0.496 | 0.496 | 1 |
| schedule_add | cpu_ms | ms | 5080 | 5080 | 5080 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 23.257 | 23.257 | 23.257 | 1 |
| schedule_add | latency p50 | ms | 15.185 | 15.185 | 15.185 | 1 |
| schedule_add | latency p95 | ms | 20.003 | 20.003 | 20.003 | 1 |
| schedule_add | latency p99 | ms | 21.048 | 21.048 | 21.048 | 1 |
| schedule_add | logical_write_bytes | bytes | 2613092966 | 2613092966 | 2613092966 | 1 |
| schedule_add | physical_write_bytes | bytes | 2613620736 | 2613620736 | 2613620736 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 64.725 | 64.725 | 64.725 | 1 |
| schedule_delete | cpu_ms | ms | 5510 | 5510 | 5510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 23.227 | 23.227 | 23.227 | 1 |
| schedule_delete | latency p50 | ms | 14.972 | 14.972 | 14.972 | 1 |
| schedule_delete | latency p95 | ms | 20.072 | 20.072 | 20.072 | 1 |
| schedule_delete | latency p99 | ms | 21.093 | 21.093 | 21.093 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2780559546 | 2780559546 | 2780559546 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2782666752 | 2782666752 | 2782666752 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 66.186 | 66.186 | 66.186 | 1 |
| schedules_list | cpu_ms | ms | 4150 | 4150 | 4150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 5.439 | 5.439 | 5.439 | 1 |
| schedules_list | latency p50 | ms | 4.38 | 4.38 | 4.38 | 1 |
| schedules_list | latency p95 | ms | 4.656 | 4.656 | 4.656 | 1 |
| schedules_list | latency p99 | ms | 4.761 | 4.761 | 4.761 | 1 |
| schedules_list | logical_write_bytes | bytes | 1305340000 | 1305340000 | 1305340000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 224.659 | 224.659 | 224.659 | 1 |
| startup | data_ready max | ms | 6808.208 | 6808.208 | 6808.208 | 1 |
| startup | data_ready p50 | ms | 6068.197 | 6068.197 | 6068.197 | 1 |
| startup | http_ready max | ms | 558.24 | 558.24 | 558.24 | 1 |
| startup | http_ready p50 | ms | 129.055 | 129.055 | 129.055 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 876370 | 876370 | 876370 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235786240 | 235786240 | 235786240 | 1 |
