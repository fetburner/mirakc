# B-delete (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:17:50+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 3006464 | 3006464 | 3006464 | 1 |
| idle | cgroup_current | bytes | 170692608 | 170692608 | 170692608 | 1 |
| idle | pss | bytes | 115512320 | 115512320 | 115512320 | 1 |
| idle | rss | bytes | 118067200 | 118067200 | 118067200 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.285 | 0.285 | 0.285 | 1 |
| program_by_id | latency p50 | ms | 0.11 | 0.11 | 0.11 | 1 |
| program_by_id | latency p95 | ms | 0.144 | 0.144 | 0.144 | 1 |
| program_by_id | latency p99 | ms | 0.164 | 0.164 | 0.164 | 1 |
| program_by_id | logical_write_bytes | bytes | 1379111 | 1379111 | 1379111 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7977.121 | 7977.121 | 7977.121 | 1 |
| programs_all | cpu_ms | ms | 51660 | 51660 | 51660 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.7 | 70.7 | 70.7 | 1 |
| programs_all | latency p50 | ms | 50.163 | 50.163 | 50.163 | 1 |
| programs_all | latency p95 | ms | 63.349 | 63.349 | 63.349 | 1 |
| programs_all | latency p99 | ms | 65.42 | 65.42 | 65.42 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872264 | 20531872264 | 20531872264 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.978 | 18.978 | 18.978 | 1 |
| programs_by_service | cpu_ms | ms | 640 | 640 | 640 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.058 | 1.058 | 1.058 | 1 |
| programs_by_service | latency p50 | ms | 0.776 | 0.776 | 0.776 | 1 |
| programs_by_service | latency p95 | ms | 0.873 | 0.873 | 0.873 | 1 |
| programs_by_service | latency p99 | ms | 0.913 | 0.913 | 0.913 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310969652 | 310969652 | 310969652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1267.4 | 1267.4 | 1267.4 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.413 | 0.413 | 0.413 | 1 |
| record_by_id | latency p50 | ms | 0.166 | 0.166 | 0.166 | 1 |
| record_by_id | latency p95 | ms | 0.208 | 0.208 | 0.208 | 1 |
| record_by_id | latency p99 | ms | 0.226 | 0.226 | 0.226 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485426 | 1485426 | 1485426 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5706.039 | 5706.039 | 5706.039 | 1 |
| records_list | cpu_ms | ms | 840 | 840 | 840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.19 | 1.19 | 1.19 | 1 |
| records_list | latency p50 | ms | 0.956 | 0.956 | 0.956 | 1 |
| records_list | latency p95 | ms | 1.048 | 1.048 | 1.048 | 1 |
| records_list | latency p99 | ms | 1.067 | 1.067 | 1.067 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1023.954 | 1023.954 | 1023.954 | 1 |
| schedule_add | cpu_ms | ms | 500 | 500 | 500 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.434 | 1.434 | 1.434 | 1 |
| schedule_add | latency p50 | ms | 0.919 | 0.919 | 0.919 | 1 |
| schedule_add | latency p95 | ms | 1.007 | 1.007 | 1.007 | 1 |
| schedule_add | latency p99 | ms | 1.04 | 1.04 | 1.04 | 1 |
| schedule_add | logical_write_bytes | bytes | 76722276 | 76722276 | 76722276 | 1 |
| schedule_add | physical_write_bytes | bytes | 82726912 | 82726912 | 82726912 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1067.802 | 1067.802 | 1067.802 | 1 |
| schedule_delete | cpu_ms | ms | 450 | 450 | 450 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.9 | 1.9 | 1.9 | 1 |
| schedule_delete | latency p50 | ms | 0.844 | 0.844 | 0.844 | 1 |
| schedule_delete | latency p95 | ms | 0.993 | 0.993 | 0.993 | 1 |
| schedule_delete | latency p99 | ms | 1.112 | 1.112 | 1.112 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70613476 | 70613476 | 70613476 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78794752 | 78794752 | 78794752 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1147.009 | 1147.009 | 1147.009 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.221 | 0.221 | 0.221 | 1 |
| schedules_list | latency p50 | ms | 0.128 | 0.128 | 0.128 | 1 |
| schedules_list | latency p95 | ms | 0.152 | 0.152 | 0.152 | 1 |
| schedules_list | latency p99 | ms | 0.165 | 0.165 | 0.165 | 1 |
| schedules_list | logical_write_bytes | bytes | 11156000 | 11156000 | 11156000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7193.756 | 7193.756 | 7193.756 | 1 |
| startup | data_ready max | ms | 425.828 | 425.828 | 425.828 | 1 |
| startup | data_ready p50 | ms | 420.472 | 420.472 | 420.472 | 1 |
| startup | http_ready max | ms | 65.51 | 65.51 | 65.51 | 1 |
| startup | http_ready p50 | ms | 57.752 | 57.752 | 57.752 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 60280 | 60280 | 60280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 213172224 | 213172224 | 213172224 | 1 |
