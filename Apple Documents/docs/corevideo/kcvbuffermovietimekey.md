---
title: "kCVBufferMovieTimeKey"
path: /documentation/corevideo/kcvbuffermovietimekey
url: https://developer.apple.com/documentation/corevideo/kcvbuffermovietimekey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVBufferMovieTimeKey

*Global Variable*

The movie time associated with the buffer. Generally only available for frames emitted by QuickTime (type `CFDictionary` containing the [`kCVBufferTimeValueKey`](kcvbuffertimevaluekey.md) and [`kCVBufferTimeScaleKey`](kcvbuffertimescalekey.md) keys).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVBufferMovieTimeKey: CFString
```

## See Also

### Constants

- [`kCVBufferTimeValueKey`](kcvbuffertimevaluekey.md) — The time value associated with the movie.
- [`kCVBufferTimeScaleKey`](kcvbuffertimescalekey.md) — The time scale associated with the movie.
