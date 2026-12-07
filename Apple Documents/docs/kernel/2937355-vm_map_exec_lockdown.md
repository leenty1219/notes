---
title: "vm_map_exec_lockdown"
path: /documentation/kernel/2937355-vm_map_exec_lockdown
url: https://developer.apple.com/documentation/kernel/2937355-vm_map_exec_lockdown
kind: func
module: Kernel
platforms: "macOS 10.13.4+"
---

# vm_map_exec_lockdown

*Function*

**Availability:** macOS 10.13.4+

```occ
kern_return_t vm_map_exec_lockdown(vm_map_t target_task);
```

## See Also

### Memory Mapping

- [`vm_map`](1585510-vm_map.md)
- [`vm_map_64`](1585418-vm_map_64.md)
- [`vm_map_page_query`](1585356-vm_map_page_query.md)
- [`vm_mapped_pages_info`](1585469-vm_mapped_pages_info.md)
- [`vm_remap`](1585336-vm_remap.md)
- [`mach_make_memory_entry`](1585446-mach_make_memory_entry.md)
- [`mach_make_memory_entry_64`](1585405-mach_make_memory_entry_64.md)
- [`mach_memory_entry_access_tracking`](2967371-mach_memory_entry_access_trackin.md)
- [`mach_memory_entry_ownership`](3143277-mach_memory_entry_ownership.md)
- [`mach_memory_entry_purgable_control`](2967372-mach_memory_entry_purgable_contr.md)
