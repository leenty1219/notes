---
title: "unmountVolume(at:options:completionHandler:)"
path: /documentation/foundation/filemanager/unmountvolume(at:options:completionhandler:)
url: https://developer.apple.com/documentation/foundation/filemanager/unmountvolume(at:options:completionhandler:)
kind: method
module: Foundation
platforms: "macOS 10.11+"
---

# unmountVolume(at:options:completionHandler:)

*Instance Method*

Starts the process of unmounting the specified volume.

**Availability:** macOS 10.11+

```swift
func unmountVolume(at url: URL, options mask: FileManager.UnmountOptions = [], completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: macOS*

```swift
func unmountVolume(at url: URL, options mask: FileManager.UnmountOptions = []) async throws
```
*Platforms: macOS*

## Parameters

- `url`: A file URL specifying the volume to be unmounted.
- `mask`: A bitmask of [`FileManager.UnmountOptions`](unmountoptions.md) that you can use to customize the unmount operation’s behavior.
- `completionHandler`: A block executed when the unmount operation completes. The block receives an error parameter which is `nil` if unmounting was successful. Otherwise, it indicates why unmounting failed.

## Discussion

If the volume is encrypted, it is relocked after being unmounted.

## See Also

### Unmounting volumes

- [`FileManager.UnmountOptions`](unmountoptions.md) — Options that specify the behavior of an unmount operation.
- [`NSFileManagerUnmountDissentingProcessIdentifierErrorKey`](../nsfilemanagerunmountdissentingprocessidentifiererrorkey.md) — The process identifier of the process that prevented a volume from unmounting.
