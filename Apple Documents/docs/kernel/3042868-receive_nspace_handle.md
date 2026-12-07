---
title: "receive_nspace_handle"
path: /documentation/kernel/3042868-receive_nspace_handle
url: https://developer.apple.com/documentation/kernel/3042868-receive_nspace_handle
kind: func
module: Kernel
platforms: "macOS 10.15+"
---

# receive_nspace_handle

*Function*

**Availability:** macOS 10.15+

```occ
kern_return_t receive_nspace_handle(mach_port_t nspace_handler_port, uint32_t pid, vfs_path_t path, int *handler_error);
```
