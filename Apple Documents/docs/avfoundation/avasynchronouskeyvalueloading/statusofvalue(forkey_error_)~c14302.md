---
title: "statusOfValue(forKey:error:)"
path: /documentation/avfoundation/avasynchronouskeyvalueloading/statusofvalue(forkey:error:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronouskeyvalueloading/statusofvalue(forkey:error:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# statusOfValue(forKey:error:)

*Instance Method*

Returns a status that indicates whether a property value is immediately available without blocking the calling thread.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
func statusOfValue(forKey key: String, error outError: NSErrorPointer) -> AVKeyValueStatus
```

## Parameters

- `key`: The property whose status you want.
- `outError`: If the status of the value for the `key` is [`AVKeyValueStatus.failed`](../avkeyvaluestatus/failed.md), the system sets this pointer to an [`NSError`](../../foundation/nserror.md) object that describes the failure.

## Return Value

The current status of the requested key.

## See Also

### Deprecated

- [Deprecated symbols](../avasynchronouskeyvalueloading-deprecated-symbols.md) — Review unsupported symbols and their replacements.
- [`loadValuesAsynchronously(forKeys:completionHandler:)`](loadvaluesasynchronously(forkeys_completionhandler_)~3a41d5.md) — Tells the asset to load the values of all of the specified keys that aren’t already loaded. *(deprecated)*
- [`AVKeyValueStatus`](../avkeyvaluestatus.md) — Values that indicate the loaded status of a property. *(deprecated)*
