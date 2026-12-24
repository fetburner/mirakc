# B-delete (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:28:38+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 165613568 | 165613568 | 165613568 | 1 |
| idle | pss | bytes | 110538752 | 110538752 | 110538752 | 1 |
| idle | rss | bytes | 113098752 | 113098752 | 113098752 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.137 | 0.137 | 0.137 | 1 |
| program_by_id | latency p99 | ms | 0.154 | 0.154 | 0.154 | 1 |
| program_by_id | logical_write_bytes | bytes | 1374913 | 1374913 | 1374913 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8269.085 | 8269.085 | 8269.085 | 1 |
| programs_all | cpu_ms | ms | 46930 | 46930 | 46930 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.874 | 61.874 | 61.874 | 1 |
| programs_all | latency p50 | ms | 47.514 | 47.514 | 47.514 | 1 |
| programs_all | latency p95 | ms | 54.656 | 54.656 | 54.656 | 1 |
| programs_all | latency p99 | ms | 58.163 | 58.163 | 58.163 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869960 | 20531869960 | 20531869960 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.872 | 20.872 | 20.872 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.319 | 2.319 | 2.319 | 1 |
| programs_by_service | latency p50 | ms | 0.698 | 0.698 | 0.698 | 1 |
| programs_by_service | latency p95 | ms | 0.787 | 0.787 | 0.787 | 1 |
| programs_by_service | latency p99 | ms | 0.832 | 0.832 | 0.832 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068784 | 311068784 | 311068784 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1389.664 | 1389.664 | 1389.664 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.41 | 1.41 | 1.41 | 1 |
| record_by_id | latency p50 | ms | 0.169 | 0.169 | 0.169 | 1 |
| record_by_id | latency p95 | ms | 0.217 | 0.217 | 0.217 | 1 |
| record_by_id | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483971 | 1483971 | 1483971 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5490.629 | 5490.629 | 5490.629 | 1 |
| records_list | cpu_ms | ms | 840 | 840 | 840 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.15 | 1.15 | 1.15 | 1 |
| records_list | latency p50 | ms | 0.919 | 0.919 | 0.919 | 1 |
| records_list | latency p95 | ms | 1.074 | 1.074 | 1.074 | 1 |
| records_list | latency p99 | ms | 1.095 | 1.095 | 1.095 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1046.586 | 1046.586 | 1046.586 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.358 | 1.358 | 1.358 | 1 |
| schedule_add | latency p50 | ms | 0.93 | 0.93 | 0.93 | 1 |
| schedule_add | latency p95 | ms | 1.034 | 1.034 | 1.034 | 1 |
| schedule_add | latency p99 | ms | 1.07 | 1.07 | 1.07 | 1 |
| schedule_add | logical_write_bytes | bytes | 76207868 | 76207868 | 76207868 | 1 |
| schedule_add | physical_write_bytes | bytes | 85024768 | 85024768 | 85024768 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1054.528 | 1054.528 | 1054.528 | 1 |
| schedule_delete | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.731 | 1.731 | 1.731 | 1 |
| schedule_delete | latency p50 | ms | 0.837 | 0.837 | 0.837 | 1 |
| schedule_delete | latency p95 | ms | 0.921 | 0.921 | 0.921 | 1 |
| schedule_delete | latency p99 | ms | 0.951 | 0.951 | 0.951 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71083988 | 71083988 | 71083988 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81559552 | 81559552 | 81559552 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1174.693 | 1174.693 | 1174.693 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.496 | 0.496 | 0.496 | 1 |
| schedules_list | latency p50 | ms | 0.14 | 0.14 | 0.14 | 1 |
| schedules_list | latency p95 | ms | 0.181 | 0.181 | 0.181 | 1 |
| schedules_list | latency p99 | ms | 0.201 | 0.201 | 0.201 | 1 |
| schedules_list | logical_write_bytes | bytes | 15923000 | 15923000 | 15923000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6488.629 | 6488.629 | 6488.629 | 1 |
| startup | data_ready max | ms | 422.655 | 422.655 | 422.655 | 1 |
| startup | data_ready p50 | ms | 411.184 | 411.184 | 411.184 | 1 |
| startup | http_ready max | ms | 65.62 | 65.62 | 65.62 | 1 |
| startup | http_ready p50 | ms | 61.944 | 61.944 | 61.944 | 1 |
| whole_run | cgroup_peak | bytes | 260775936 | 260775936 | 260775936 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 54570 | 54570 | 54570 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 203493376 | 203493376 | 203493376 | 1 |
