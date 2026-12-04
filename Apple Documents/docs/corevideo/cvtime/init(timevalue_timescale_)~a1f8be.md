---
title: "init(timeValue:timeScale:)"
path: /documentation/corevideo/cvtime/init(timevalue:timescale:)
url: https://developer.apple.com/documentation/corevideo/cvtime/init(timevalue:timescale:)
kind: init
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(timeValue:timeScale:)

*Initializer*

Initialize a valid CVTime value. Note: When `timeValue` has nonzero value, `timeScale` must be greater than 0.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
@backDeployed(before: macOS 26.0, iOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0)
init(timeValue: Int64, timeScale: Int32)
```
