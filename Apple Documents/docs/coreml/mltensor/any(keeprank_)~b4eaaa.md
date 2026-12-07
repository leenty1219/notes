---
title: "any(keepRank:)"
path: /documentation/coreml/mltensor/any(keeprank:)
url: https://developer.apple.com/documentation/coreml/mltensor/any(keeprank:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# any(keepRank:)

*Instance Method*

Computes logical OR on elements across all dimensions of a tensor where the scalar type of the tensor is expected to be Boolean.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func any(keepRank: Bool = false) -> MLTensor
```

## Parameters

- `keepRank`: A Boolean indicating whether to keep the reduced axes or not. The default value is `false`.

## Return Value

The reduced tensor.

## See Also

### Performing a logical OR operation

- [`any(alongAxes:keepRank:)`](any(alongaxes_keeprank_)~372eee.md) — Computes logical OR on elements across the specified axes of a tensor where the scalar type of the tensor is expected to be Boolean.
