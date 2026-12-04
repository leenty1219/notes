---
title: "init(senselSitingOffsets:blackLevel:whiteLevel:whiteBalanceCCT:whiteBalanceRedFactor:whiteBalanceBlueFactor:colorMatrix:gainFactor:recommendedCrop:extensions:)"
path: /documentation/corevideo/cvproresrawmetadata/init(senselsitingoffsets:blacklevel:whitelevel:whitebalancecct:whitebalanceredfactor:whitebalancebluefactor:colormatrix:gainfactor:recommendedcrop:extensions:)
url: https://developer.apple.com/documentation/corevideo/cvproresrawmetadata/init(senselsitingoffsets:blacklevel:whitelevel:whitebalancecct:whitebalanceredfactor:whitebalancebluefactor:colormatrix:gainfactor:recommendedcrop:extensions:)
kind: init
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(senselSitingOffsets:blackLevel:whiteLevel:whiteBalanceCCT:whiteBalanceRedFactor:whiteBalanceBlueFactor:colorMatrix:gainFactor:recommendedCrop:extensions:)

*Initializer*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(senselSitingOffsets: CVSenselSitingOffsets = .zero, blackLevel: Int32, whiteLevel: Int32, whiteBalanceCCT: Float32? = nil, whiteBalanceRedFactor: Float32, whiteBalanceBlueFactor: Float32, colorMatrix: InlineArray<9, Float32>, gainFactor: Float32, recommendedCrop: CVProResRawMetadata.RecommendedCrop = .zero, extensions: Data? = nil)
```
