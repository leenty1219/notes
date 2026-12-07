---
title: "statusOfValueForKey:error:"
path: /documentation/avfoundation/avmetadataitem/statusofvalueforkey:error:
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/statusofvalueforkey:error:
kind: method
module: AVFoundation
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# statusOfValueForKey:error:

*Instance Method*

Reports whether the value for a given key is immediately available without blocking.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
- (AVKeyValueStatus) statusOfValueForKey:(NSString *) key error:(NSError **) outError;
```

## Parameters

- `key`: The key whose status you want.
- `outError`: If the status of the value for the key is [`AVKeyValueStatus.failed`](../avkeyvaluestatus/failed.md), upon return contains an [`NSError`](../../foundation/nserror.md) object that describes the failure that occurred.

## Return Value

The current loading status of the value for `key`.

## Discussion

For full discussion, see [`AVAsynchronousKeyValueLoading`](../avasynchronouskeyvalueloading.md).

## See Also

### Accessing values

- [`value`](value.md) — The value of the metadata item. *(deprecated)*
- [`extraAttributes`](extraattributes.md) — A dictionary of additional attributes for a metadata item. *(deprecated)*
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string. *(deprecated)*
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number. *(deprecated)*
- [`dateValue`](datevalue.md) — The value of the metadata item as a date. *(deprecated)*
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value. *(deprecated)*
- [`loadValuesAsynchronouslyForKeys:completionHandler:`](loadvaluesasynchronouslyforkeys_completionhandler_~5f7711.md) — Tells the object to load the values of any of the specified keys that aren’t already loaded.
