---
title: "init(cgImage:orientation:constraint:options:)"
path: /documentation/coreml/mlfeaturevalue/init(cgimage:orientation:constraint:options:)-1djlw
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/init(cgimage:orientation:constraint:options:)-1djlw
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(cgImage:orientation:constraint:options:)

*Initializer*

Construct image feature value from CGImage w/ specified orientation, using the size and type information required by feature description

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(cgImage: CGImage, orientation: CGImagePropertyOrientation, constraint: MLImageConstraint, options: [MLFeatureValue.ImageOption : Any]? = nil) throws
```
