---
title: "NSFileManagerUnmountDissentingProcessIdentifierErrorKey"
path: /documentation/foundation/nsfilemanagerunmountdissentingprocessidentifiererrorkey
url: https://developer.apple.com/documentation/foundation/nsfilemanagerunmountdissentingprocessidentifiererrorkey
kind: var
module: Foundation
platforms: "macOS 10.11+"
---

# NSFileManagerUnmountDissentingProcessIdentifierErrorKey

*Global Variable*

The process identifier of the process that prevented a volume from unmounting.

**Availability:** macOS 10.11+

```swift
let NSFileManagerUnmountDissentingProcessIdentifierErrorKey: String
```

## Discussion

If [`unmountVolume(at:options:completionHandler:)`](filemanager/unmountvolume(at_options_completionhandler_)~ad772d.md) fails, the error sent to its completion handler will contain a `userInfo` dictionary with this string as one of its keys. The value is the process identifier of the process that prevented the unmounting, as an [`NSNumber`](nsnumber.md).

## See Also

### Unmounting volumes

- [`unmountVolume(at:options:completionHandler:)`](filemanager/unmountvolume(at_options_completionhandler_)~ad772d.md) — Starts the process of unmounting the specified volume.
- [`FileManager.UnmountOptions`](filemanager/unmountoptions.md) — Options that specify the behavior of an unmount operation.
