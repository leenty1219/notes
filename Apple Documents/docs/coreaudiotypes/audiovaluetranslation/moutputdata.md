---
title: "mOutputData"
path: /documentation/coreaudiotypes/audiovaluetranslation/moutputdata
url: https://developer.apple.com/documentation/coreaudiotypes/audiovaluetranslation/moutputdata
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mOutputData

*Instance Property*

The buffer to hold the result of the translation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mOutputData: UnsafeMutableRawPointer
```

## See Also

### Instance Properties

- [`mInputData`](minputdata.md) — The buffer containing the data to be translated.
- [`mInputDataSize`](minputdatasize.md) — The number of bytes in the buffer pointed at by `mInputData`.
- [`mOutputDataSize`](moutputdatasize.md) — The number of bytes in the buffer pointed at by `mOutputData`.
