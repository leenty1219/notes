---
title: "getMultiArrayForStateNamed:handler:"
path: /documentation/coreml/mlstate/getmultiarrayforstatenamed:handler:
url: https://developer.apple.com/documentation/coreml/mlstate/getmultiarrayforstatenamed:handler:
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# getMultiArrayForStateNamed:handler:

*Instance Method*

Gets a mutable view into a state buffer.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
- (void) getMultiArrayForStateNamed:(NSString *) stateName handler:(void (^)(MLMultiArray *buffer)) handler;
```

## Parameters

- `handler`: Block to access the state buffer through `MLMultiArray`.

## Discussion

The underlying state buffer’s address can differ for each call; one shall not access the state buffer outside of the closure.
