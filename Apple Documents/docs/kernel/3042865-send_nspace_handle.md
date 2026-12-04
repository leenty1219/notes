---
title: "send_nspace_handle"
path: /documentation/kernel/3042865-send_nspace_handle
url: https://developer.apple.com/documentation/kernel/3042865-send_nspace_handle
kind: func
module: Kernel
platforms: "macOS 10.15+"
---

# send_nspace_handle

*Function*

**Availability:** macOS 10.15+

```occ
kern_return_t send_nspace_handle(mach_port_t nspace_handler_port, uint32_t pid, vfs_path_t path, int *handler_error);
```
