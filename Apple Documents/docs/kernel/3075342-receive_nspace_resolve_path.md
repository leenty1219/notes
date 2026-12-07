---
title: "receive_nspace_resolve_path"
path: /documentation/kernel/3075342-receive_nspace_resolve_path
url: https://developer.apple.com/documentation/kernel/3075342-receive_nspace_resolve_path
kind: func
module: Kernel
platforms: "macOS 10.15+"
---

# receive_nspace_resolve_path

*Function*

**Availability:** macOS 10.15+

```occ
kern_return_t receive_nspace_resolve_path(mach_port_t nspace_handler_port, uint32_t req_id, uint32_t pid, uint32_t op, nspace_path_t path, int *resolve_error);
```
