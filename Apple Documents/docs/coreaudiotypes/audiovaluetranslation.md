---
title: "AudioValueTranslation"
path: /documentation/coreaudiotypes/audiovaluetranslation
url: https://developer.apple.com/documentation/coreaudiotypes/audiovaluetranslation
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioValueTranslation

*Structure*

A structure that stores buffers to use in translation operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioValueTranslation
```

## Topics

### Initializers

- [`init(mInputData:mInputDataSize:mOutputData:mOutputDataSize:)`](audiovaluetranslation/init(minputdata_minputdatasize_moutputdata_moutputdatasize_)~df9ac5.md)

### Instance Properties

- [`mInputData`](audiovaluetranslation/minputdata.md) — The buffer containing the data to be translated.
- [`mInputDataSize`](audiovaluetranslation/minputdatasize.md) — The number of bytes in the buffer pointed at by `mInputData`.
- [`mOutputData`](audiovaluetranslation/moutputdata.md) — The buffer to hold the result of the translation.
- [`mOutputDataSize`](audiovaluetranslation/moutputdatasize.md) — The number of bytes in the buffer pointed at by `mOutputData`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Values

- [`AudioValueRange`](audiovaluerange.md) — A structure that represents a continuous range of values.
