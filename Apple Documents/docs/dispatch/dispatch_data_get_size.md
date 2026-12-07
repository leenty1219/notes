---
title: "dispatch_data_get_size"
path: /documentation/dispatch/dispatch_data_get_size
url: https://developer.apple.com/documentation/dispatch/dispatch_data_get_size
kind: func
module: Dispatch
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# dispatch_data_get_size

*Function*

Returns the logical size of the memory managed by a dispatch data object

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern size_t dispatch_data_get_size(dispatch_data_t data);
```

## Parameters

- `data`: The dispatch data object to query

## Return Value

The number of bytes represented by the data object.

## Discussion

For data objects that represent multiple noncontiguous memory regions, the size reported by this function is the sum of the sizes of the individual regions.
