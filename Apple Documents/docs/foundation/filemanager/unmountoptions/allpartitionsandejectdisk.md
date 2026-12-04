---
title: "allPartitionsAndEjectDisk"
path: /documentation/foundation/filemanager/unmountoptions/allpartitionsandejectdisk
url: https://developer.apple.com/documentation/foundation/filemanager/unmountoptions/allpartitionsandejectdisk
kind: property
module: Foundation
platforms: "macOS 10.11+"
---

# allPartitionsAndEjectDisk

*Type Property*

Specifies that all partitions on an unmountable disk should be unmounted.

**Availability:** macOS 10.11+

```swift
static var allPartitionsAndEjectDisk: FileManager.UnmountOptions { get }
```

## Discussion

If the volume is on a partitioned disk, this option unmounts all volumes on that disk. Then, then the disk is ejected (if it is ejectable).

## See Also

### Unmount Behavior

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates an unmount option set from the given raw value.
- [`withoutUI`](withoutui.md) — Specifies that no UI should accompany the unmount operation.
