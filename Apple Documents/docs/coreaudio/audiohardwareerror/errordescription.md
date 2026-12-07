---
title: "errorDescription"
path: /documentation/coreaudio/audiohardwareerror/errordescription
url: https://developer.apple.com/documentation/coreaudio/audiohardwareerror/errordescription
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# errorDescription

*Instance Property*

Provides localized descriptions for the error constants unique to HAL . Note that the HAL’s functions can and will return other codes that are not covered here, in which case no description is provided.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var errorDescription: String? { get }
```
