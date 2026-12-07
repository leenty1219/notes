---
title: "loadValuesAsynchronouslyForKeys:completionHandler:"
path: /documentation/avfoundation/avmetadataitem/loadvaluesasynchronouslyforkeys:completionhandler:
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/loadvaluesasynchronouslyforkeys:completionhandler:
kind: method
module: AVFoundation
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# loadValuesAsynchronouslyForKeys:completionHandler:

*Instance Method*

Tells the object to load the values of any of the specified keys that aren’t already loaded.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
- (void) loadValuesAsynchronouslyForKeys:(NSArray<NSString *> *) keys completionHandler:(void (^)()) handler;
```

## Parameters

- `keys`: An array of [`NSString`](../../foundation/nsstring.md) objects, each of which represents one of the required keys.
- `handler`: The block to invoke when loading succeeds, fails, or is canceled.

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
- [`statusOfValueForKey:error:`](statusofvalueforkey_error_~87491c.md) — Reports whether the value for a given key is immediately available without blocking.
