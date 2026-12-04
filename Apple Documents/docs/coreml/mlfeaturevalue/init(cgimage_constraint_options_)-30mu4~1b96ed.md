---
title: "init(cgImage:constraint:options:)"
path: /documentation/coreml/mlfeaturevalue/init(cgimage:constraint:options:)-30mu4
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/init(cgimage:constraint:options:)-30mu4
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(cgImage:constraint:options:)

*Initializer*

Construct image feature value from CGImage, using the size and type information required by feature description (orientation is assumed to be kCGImagePropertyOrientationUp)

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(cgImage: CGImage, constraint: MLImageConstraint, options: [MLFeatureValue.ImageOption : Any]? = nil) throws
```
