# A-prime (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T06:55:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 15317 | 15317 | 15317 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169238528 | 169238528 | 169238528 | 1 |
| idle | pss | bytes | 113636352 | 113636352 | 113636352 | 1 |
| idle | rss | bytes | 116142080 | 116142080 | 116142080 | 1 |
| program_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p50 | ms | 0.168 | 0.168 | 0.168 | 1 |
| program_by_id | latency p95 | ms | 0.209 | 0.209 | 0.209 | 1 |
| program_by_id | latency p99 | ms | 0.226 | 0.226 | 0.226 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5769.662 | 5769.662 | 5769.662 | 1 |
| programs_all | cpu_ms | ms | 45260 | 45260 | 45260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.848 | 65.848 | 65.848 | 1 |
| programs_all | latency p50 | ms | 45.25 | 45.25 | 45.25 | 1 |
| programs_all | latency p95 | ms | 50.741 | 50.741 | 50.741 | 1 |
| programs_all | latency p99 | ms | 55.638 | 55.638 | 55.638 | 1 |
| programs_all | logical_write_bytes | bytes | 20531856008 | 20531856008 | 20531856008 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.829 | 21.829 | 21.829 | 1 |
| programs_by_service | cpu_ms | ms | 620 | 620 | 620 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.004 | 1.004 | 1.004 | 1 |
| programs_by_service | latency p50 | ms | 0.748 | 0.748 | 0.748 | 1 |
| programs_by_service | latency p95 | ms | 0.859 | 0.859 | 0.859 | 1 |
| programs_by_service | latency p99 | ms | 0.908 | 0.908 | 0.908 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1294.187 | 1294.187 | 1294.187 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.395 | 0.395 | 0.395 | 1 |
| record_by_id | latency p50 | ms | 0.224 | 0.224 | 0.224 | 1 |
| record_by_id | latency p95 | ms | 0.3 | 0.3 | 0.3 | 1 |
| record_by_id | latency p99 | ms | 0.338 | 0.338 | 0.338 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485267 | 1485267 | 1485267 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4073.943 | 4073.943 | 4073.943 | 1 |
| records_list | cpu_ms | ms | 1340 | 1340 | 1340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.141 | 2.141 | 2.141 | 1 |
| records_list | latency p50 | ms | 1.494 | 1.494 | 1.494 | 1 |
| records_list | latency p95 | ms | 1.6 | 1.6 | 1.6 | 1 |
| records_list | latency p99 | ms | 1.793 | 1.793 | 1.793 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 656.282 | 656.282 | 656.282 | 1 |
| schedule_add | cpu_ms | ms | 1470 | 1470 | 1470 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 15.429 | 15.429 | 15.429 | 1 |
| schedule_add | latency p50 | ms | 5.008 | 5.008 | 5.008 | 1 |
| schedule_add | latency p95 | ms | 8.964 | 8.964 | 8.964 | 1 |
| schedule_add | latency p99 | ms | 9.223 | 9.223 | 9.223 | 1 |
| schedule_add | logical_write_bytes | bytes | 1004999844 | 1004999844 | 1004999844 | 1 |
| schedule_add | physical_write_bytes | bytes | 1005453312 | 1005453312 | 1005453312 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 196.472 | 196.472 | 196.472 | 1 |
| schedule_delete | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.608 | 11.608 | 11.608 | 1 |
| schedule_delete | latency p50 | ms | 4.909 | 4.909 | 4.909 | 1 |
| schedule_delete | latency p95 | ms | 8.922 | 8.922 | 8.922 | 1 |
| schedule_delete | latency p99 | ms | 9.623 | 9.623 | 9.623 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1011449523 | 1011449523 | 1011449523 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1013518336 | 1013518336 | 1013518336 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 214.466 | 214.466 | 214.466 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.476 | 0.476 | 0.476 | 1 |
| schedules_list | latency p50 | ms | 0.139 | 0.139 | 0.139 | 1 |
| schedules_list | latency p95 | ms | 0.201 | 0.201 | 0.201 | 1 |
| schedules_list | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| schedules_list | logical_write_bytes | bytes | 12659000 | 12659000 | 12659000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6386.606 | 6386.606 | 6386.606 | 1 |
| startup | data_ready max | ms | 1875.269 | 1875.269 | 1875.269 | 1 |
| startup | data_ready p50 | ms | 1572.973 | 1572.973 | 1572.973 | 1 |
| startup | http_ready max | ms | 962.726 | 962.726 | 962.726 | 1 |
| startup | http_ready p50 | ms | 688.456 | 688.456 | 688.456 | 1 |
| whole_run | cgroup_peak | bytes | 281460736 | 281460736 | 281460736 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 55550 | 55550 | 55550 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 223219712 | 223219712 | 223219712 | 1 |
