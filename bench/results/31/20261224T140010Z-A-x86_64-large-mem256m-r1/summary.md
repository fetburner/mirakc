# A (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T14:00:10+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1606995 | 1606995 | 1606995 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 239910912 | 239910912 | 239910912 | 1 |
| idle | pss | bytes | 128154624 | 128154624 | 128154624 | 1 |
| idle | rss | bytes | 130576384 | 130576384 | 130576384 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 4.307 | 4.307 | 4.307 | 1 |
| program_by_id | latency p50 | ms | 0.238 | 0.238 | 0.238 | 1 |
| program_by_id | latency p95 | ms | 0.273 | 0.273 | 0.273 | 1 |
| program_by_id | latency p99 | ms | 0.295 | 0.295 | 0.295 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389557 | 1389557 | 1389557 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3888.807 | 3888.807 | 3888.807 | 1 |
| programs_all | cpu_ms | ms | 67950 | 67950 | 67950 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 92.369 | 92.369 | 92.369 | 1 |
| programs_all | latency p50 | ms | 65.483 | 65.483 | 65.483 | 1 |
| programs_all | latency p95 | ms | 84.15 | 84.15 | 84.15 | 1 |
| programs_all | latency p99 | ms | 88.989 | 88.989 | 88.989 | 1 |
| programs_all | logical_write_bytes | bytes | 20531864368 | 20531864368 | 20531864368 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.289 | 14.289 | 14.289 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.838 | 1.838 | 1.838 | 1 |
| programs_by_service | latency p50 | ms | 1.052 | 1.052 | 1.052 | 1 |
| programs_by_service | latency p95 | ms | 1.185 | 1.185 | 1.185 | 1 |
| programs_by_service | latency p99 | ms | 1.258 | 1.258 | 1.258 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311064345 | 311064345 | 311064345 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 937.619 | 937.619 | 937.619 | 1 |
| record_by_id | cpu_ms | ms | 170 | 170 | 170 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.922 | 0.922 | 0.922 | 1 |
| record_by_id | latency p50 | ms | 0.437 | 0.437 | 0.437 | 1 |
| record_by_id | latency p95 | ms | 0.504 | 0.504 | 0.504 | 1 |
| record_by_id | latency p99 | ms | 0.63 | 0.63 | 0.63 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474485 | 1474485 | 1474485 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2280.772 | 2280.772 | 2280.772 | 1 |
| records_list | cpu_ms | ms | 685940 | 685940 | 685940 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1801.015 | 1801.015 | 1801.015 | 1 |
| records_list | latency p50 | ms | 1683.838 | 1683.838 | 1683.838 | 1 |
| records_list | latency p95 | ms | 1732.391 | 1732.391 | 1732.391 | 1 |
| records_list | latency p99 | ms | 1777.617 | 1777.617 | 1777.617 | 1 |
| records_list | logical_write_bytes | bytes | 12853820488 | 12853820488 | 12853820488 | 1 |
| records_list | physical_write_bytes | bytes | 30990336 | 30990336 | 30990336 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.593 | 0.593 | 0.593 | 1 |
| schedule_add | cpu_ms | ms | 5440 | 5440 | 5440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.785 | 9.785 | 9.785 | 1 |
| schedule_add | latency p50 | ms | 6.488 | 6.488 | 6.488 | 1 |
| schedule_add | latency p95 | ms | 8.794 | 8.794 | 8.794 | 1 |
| schedule_add | latency p99 | ms | 9.179 | 9.179 | 9.179 | 1 |
| schedule_add | logical_write_bytes | bytes | 2581462331 | 2581462331 | 2581462331 | 1 |
| schedule_add | physical_write_bytes | bytes | 2581979136 | 2581979136 | 2581979136 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 150.15 | 150.15 | 150.15 | 1 |
| schedule_delete | cpu_ms | ms | 5920 | 5920 | 5920 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10 | 10 | 10 | 1 |
| schedule_delete | latency p50 | ms | 6.513 | 6.513 | 6.513 | 1 |
| schedule_delete | latency p95 | ms | 8.729 | 8.729 | 8.729 | 1 |
| schedule_delete | latency p99 | ms | 9.094 | 9.094 | 9.094 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2746877634 | 2746877634 | 2746877634 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2748964864 | 2748964864 | 2748964864 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 152.69 | 152.69 | 152.69 | 1 |
| schedules_list | cpu_ms | ms | 4060 | 4060 | 4060 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.292 | 6.292 | 6.292 | 1 |
| schedules_list | latency p50 | ms | 4.573 | 4.573 | 4.573 | 1 |
| schedules_list | latency p95 | ms | 5 | 5 | 5 | 1 |
| schedules_list | latency p99 | ms | 5.236 | 5.236 | 5.236 | 1 |
| schedules_list | logical_write_bytes | bytes | 1287455000 | 1287455000 | 1287455000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 215.693 | 215.693 | 215.693 | 1 |
| startup | data_ready max | ms | 3561.318 | 3561.318 | 3561.318 | 1 |
| startup | data_ready p50 | ms | 3480.423 | 3480.423 | 3480.423 | 1 |
| startup | http_ready max | ms | 63.087 | 63.087 | 63.087 | 1 |
| startup | http_ready p50 | ms | 58.008 | 58.008 | 58.008 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 849810 | 849810 | 849810 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232988672 | 232988672 | 232988672 | 1 |
