---
title: "subscript(scalarAt:)"
path: /documentation/coreml/mlshapedarrayprotocol/subscript(scalarat:)-6yvwm
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/subscript(scalarat:)-6yvwm
kind: subscript
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(scalarAt:)

*Instance Subscript*

The scalar value at the indices.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript(scalarAt indices: Int...) -> Self.Scalar { get set }
```

## Parameters

- `indices`: The indices to a scalar

## Overview

The subscript returns scalar value of the slice pointed by the specified indices. It raises a runtime error if the specified indices is not a scalar.
