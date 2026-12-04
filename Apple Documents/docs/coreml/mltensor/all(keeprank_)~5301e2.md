---
title: "all(keepRank:)"
path: /documentation/coreml/mltensor/all(keeprank:)
url: https://developer.apple.com/documentation/coreml/mltensor/all(keeprank:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# all(keepRank:)

*Instance Method*

Computes logical AND on elements across all axes of a tensor where the scalar type of the tensor is expected to be Boolean.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func all(keepRank: Bool = false) -> MLTensor
```

## Parameters

- `keepRank`: A Boolean indicating whether to keep the reduced axes or not. The default value is `false`.

## Return Value

The reduced Boolean tensor.

## See Also

### Performing a logical AND operation

- [`all(alongAxes:keepRank:)`](all(alongaxes_keeprank_)~ddc199.md) — Computes logical AND on elements across the specified axes of a tensor where the scalar type of the tensor is expected to be Boolean.
