---
title: "withoutUI"
path: /documentation/foundation/filemanager/unmountoptions/withoutui
url: https://developer.apple.com/documentation/foundation/filemanager/unmountoptions/withoutui
kind: property
module: Foundation
platforms: "macOS 10.11+"
---

# withoutUI

*Type Property*

Specifies that no UI should accompany the unmount operation.

**Availability:** macOS 10.11+

```swift
static var withoutUI: FileManager.UnmountOptions { get }
```

## Discussion

If this option is not specified when calling [`unmountVolume(at:options:completionHandler:)`](../unmountvolume(at_options_completionhandler_)~ad772d.md), any needed UI will delay completion of the completion handler.

## See Also

### Unmount Behavior

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates an unmount option set from the given raw value.
- [`allPartitionsAndEjectDisk`](allpartitionsandejectdisk.md) — Specifies that all partitions on an unmountable disk should be unmounted.
