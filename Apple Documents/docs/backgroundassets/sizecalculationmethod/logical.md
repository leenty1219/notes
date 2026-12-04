---
title: "SizeCalculationMethod.logical"
path: /documentation/backgroundassets/sizecalculationmethod/logical
url: https://developer.apple.com/documentation/backgroundassets/sizecalculationmethod/logical
kind: case
module: Background Assets
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+"
---

# SizeCalculationMethod.logical

*Case*

A calculation method that counts the number of bytes in a file.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+

```swift
case logical
```

## Discussion

The result of a “logical” size calculation for a file may be greater or less than the actual number of bytes that a file takes up on disk due to file-system features like alignment or compression.
