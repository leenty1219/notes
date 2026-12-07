---
title: "SizeCalculationMethod.allocated"
path: /documentation/backgroundassets/sizecalculationmethod/allocated
url: https://developer.apple.com/documentation/backgroundassets/sizecalculationmethod/allocated
kind: case
module: Background Assets
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+"
---

# SizeCalculationMethod.allocated

*Case*

A calculation method that counts the number of bytes that the file system allocated for a file.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+

```swift
case allocated
```

## Discussion

The result of an “allocated” size calculation for a file roughly corresponds to the number of bytes that would newly be made available if the file were removed.
