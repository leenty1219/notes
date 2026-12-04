---
title: "underlyingErrors"
path: /documentation/foundation/cocoaerror/underlyingerrors
url: https://developer.apple.com/documentation/foundation/cocoaerror/underlyingerrors
kind: property
module: Foundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# underlyingErrors

*Instance Property*

A list of underlying errors, if any. It includes the values of both NSUnderlyingErrorKey and NSMultipleUnderlyingErrorsKey. If there are no underlying errors, returns an empty array.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var underlyingErrors: [any Error] { get }
```
