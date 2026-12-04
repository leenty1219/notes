---
title: "FileManager.UnmountOptions"
path: /documentation/foundation/filemanager/unmountoptions
url: https://developer.apple.com/documentation/foundation/filemanager/unmountoptions
kind: struct
module: Foundation
platforms: "macOS 10.11+"
---

# FileManager.UnmountOptions

*Structure*

Options that specify the behavior of an unmount operation.

**Availability:** macOS 10.11+

```swift
struct UnmountOptions
```

## Topics

### Unmount Behavior

- [`init(rawValue:)`](unmountoptions/init(rawvalue_)~856649.md) — Creates an unmount option set from the given raw value.
- [`allPartitionsAndEjectDisk`](unmountoptions/allpartitionsandejectdisk.md) — Specifies that all partitions on an unmountable disk should be unmounted.
- [`withoutUI`](unmountoptions/withoutui.md) — Specifies that no UI should accompany the unmount operation.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Unmounting volumes

- [`unmountVolume(at:options:completionHandler:)`](unmountvolume(at_options_completionhandler_)~ad772d.md) — Starts the process of unmounting the specified volume.
- [`NSFileManagerUnmountDissentingProcessIdentifierErrorKey`](../nsfilemanagerunmountdissentingprocessidentifiererrorkey.md) — The process identifier of the process that prevented a volume from unmounting.
