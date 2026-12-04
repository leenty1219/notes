---
title: "passDescriptions"
path: /documentation/avfoundation/avassetwriterinput/multipasscontroller/passdescriptions
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/multipasscontroller/passdescriptions
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# passDescriptions

*Instance Property*

An async sequence of pass descriptions to iterate over if multi-pass is supported. This property is nil when multi-pass is not supported.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var passDescriptions: (some AsyncSequence<AVAssetWriterInputPassDescription, Never>)? { get }
```
