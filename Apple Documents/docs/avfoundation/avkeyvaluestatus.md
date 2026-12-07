---
title: "AVKeyValueStatus"
path: /documentation/avfoundation/avkeyvaluestatus
url: https://developer.apple.com/documentation/avfoundation/avkeyvaluestatus
kind: enum
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# AVKeyValueStatus

*Enumeration*

Values that indicate the loaded status of a property.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
enum AVKeyValueStatus
```

## Topics

### Status values

- [`AVKeyValueStatus.unknown`](avkeyvaluestatus/unknown.md) — The property value’s status is unknown. *(deprecated)*
- [`AVKeyValueStatus.loading`](avkeyvaluestatus/loading.md) — The system is loading the property value. *(deprecated)*
- [`AVKeyValueStatus.loaded`](avkeyvaluestatus/loaded.md) — The property value is ready to use. *(deprecated)*
- [`AVKeyValueStatus.failed`](avkeyvaluestatus/failed.md) — The system is unable to load the property value. *(deprecated)*
- [`AVKeyValueStatus.cancelled`](avkeyvaluestatus/cancelled.md) — You canceled loading a property value. *(deprecated)*

### Initializers

- [`init(rawValue:)`](avkeyvaluestatus/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [Deprecated symbols](avasynchronouskeyvalueloading-deprecated-symbols.md) — Review unsupported symbols and their replacements.
- [`loadValuesAsynchronously(forKeys:completionHandler:)`](avasynchronouskeyvalueloading/loadvaluesasynchronously(forkeys_completionhandler_)~3a41d5.md) — Tells the asset to load the values of all of the specified keys that aren’t already loaded. *(deprecated)*
- [`statusOfValue(forKey:error:)`](avasynchronouskeyvalueloading/statusofvalue(forkey_error_)~c14302.md) — Returns a status that indicates whether a property value is immediately available without blocking the calling thread. *(deprecated)*
