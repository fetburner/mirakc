# A (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:24:23+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 18348 | 18348 | 18348 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 170655744 | 170655744 | 170655744 | 1 |
| idle | pss | bytes | 115499008 | 115499008 | 115499008 | 1 |
| idle | rss | bytes | 117932032 | 117932032 | 117932032 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | latency p50 | ms | 0.138 | 0.138 | 0.138 | 1 |
| program_by_id | latency p95 | ms | 0.171 | 0.171 | 0.171 | 1 |
| program_by_id | latency p99 | ms | 0.191 | 0.191 | 0.191 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393184 | 1393184 | 1393184 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6535.226 | 6535.226 | 6535.226 | 1 |
| programs_all | cpu_ms | ms | 71350 | 71350 | 71350 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 96.394 | 96.394 | 96.394 | 1 |
| programs_all | latency p50 | ms | 64.227 | 64.227 | 64.227 | 1 |
| programs_all | latency p95 | ms | 87.901 | 87.901 | 87.901 | 1 |
| programs_all | latency p99 | ms | 90.743 | 90.743 | 90.743 | 1 |
| programs_all | logical_write_bytes | bytes | 20531856248 | 20531856248 | 20531856248 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.86 | 13.86 | 13.86 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.581 | 1.581 | 1.581 | 1 |
| programs_by_service | latency p50 | ms | 0.997 | 0.997 | 0.997 | 1 |
| programs_by_service | latency p95 | ms | 1.212 | 1.212 | 1.212 | 1 |
| programs_by_service | latency p99 | ms | 1.288 | 1.288 | 1.288 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310827684 | 310827684 | 310827684 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1000.26 | 1000.26 | 1000.26 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.416 | 0.416 | 0.416 | 1 |
| record_by_id | latency p50 | ms | 0.204 | 0.204 | 0.204 | 1 |
| record_by_id | latency p95 | ms | 0.237 | 0.237 | 0.237 | 1 |
| record_by_id | latency p99 | ms | 0.248 | 0.248 | 0.248 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480290 | 1480290 | 1480290 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4564.268 | 4564.268 | 4564.268 | 1 |
| records_list | cpu_ms | ms | 5060 | 5060 | 5060 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 8.042 | 8.042 | 8.042 | 1 |
| records_list | latency p50 | ms | 5.5 | 5.5 | 5.5 | 1 |
| records_list | latency p95 | ms | 6.432 | 6.432 | 6.432 | 1 |
| records_list | latency p99 | ms | 6.726 | 6.726 | 6.726 | 1 |
| records_list | logical_write_bytes | bytes | 129047440 | 129047440 | 129047440 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 185.521 | 185.521 | 185.521 | 1 |
| schedule_add | cpu_ms | ms | 1920 | 1920 | 1920 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 12.868 | 12.868 | 12.868 | 1 |
| schedule_add | latency p50 | ms | 3.43 | 3.43 | 3.43 | 1 |
| schedule_add | latency p95 | ms | 9.823 | 9.823 | 9.823 | 1 |
| schedule_add | latency p99 | ms | 10 | 10 | 10 | 1 |
| schedule_add | logical_write_bytes | bytes | 1016919801 | 1016919801 | 1016919801 | 1 |
| schedule_add | physical_write_bytes | bytes | 1017430016 | 1017430016 | 1017430016 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 231.448 | 231.448 | 231.448 | 1 |
| schedule_delete | cpu_ms | ms | 1960 | 1960 | 1960 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.583 | 12.583 | 12.583 | 1 |
| schedule_delete | latency p50 | ms | 3.218 | 3.218 | 3.218 | 1 |
| schedule_delete | latency p95 | ms | 9.75 | 9.75 | 9.75 | 1 |
| schedule_delete | latency p99 | ms | 9.992 | 9.992 | 9.992 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1024071452 | 1024071452 | 1024071452 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1026170880 | 1026170880 | 1026170880 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 246.883 | 246.883 | 246.883 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.342 | 0.342 | 0.342 | 1 |
| schedules_list | latency p50 | ms | 0.169 | 0.169 | 0.169 | 1 |
| schedules_list | latency p95 | ms | 0.198 | 0.198 | 0.198 | 1 |
| schedules_list | latency p99 | ms | 0.213 | 0.213 | 0.213 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5457.133 | 5457.133 | 5457.133 | 1 |
| startup | data_ready max | ms | 601.591 | 601.591 | 601.591 | 1 |
| startup | data_ready p50 | ms | 576.746 | 576.746 | 576.746 | 1 |
| startup | http_ready max | ms | 75.472 | 75.472 | 75.472 | 1 |
| startup | http_ready p50 | ms | 69.237 | 69.237 | 69.237 | 1 |
| whole_run | cgroup_peak | bytes | 268591104 | 268591104 | 268591104 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 89990 | 89990 | 89990 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 210796544 | 210796544 | 210796544 | 1 |
