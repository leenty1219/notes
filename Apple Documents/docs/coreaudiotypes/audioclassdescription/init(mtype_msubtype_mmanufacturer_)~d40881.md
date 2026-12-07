---
title: "init(mType:mSubType:mManufacturer:)"
path: /documentation/coreaudiotypes/audioclassdescription/init(mtype:msubtype:mmanufacturer:)
url: https://developer.apple.com/documentation/coreaudiotypes/audioclassdescription/init(mtype:msubtype:mmanufacturer:)
kind: init
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(mType:mSubType:mManufacturer:)

*Initializer*

Creates an audio class description for the type, subtype, and manufacturer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(mType: OSType, mSubType: OSType, mManufacturer: OSType)
```

## Parameters

- `mType`: A four character code that a manufacturer defines for a codec type.
- `mSubType`: A four character code that a manufacturer defines for a codec subtype.
- `mManufacturer`: A four character code that identifies a codec manufacturer.

## See Also

### Initializers

- [`init()`](init().md) — Creates an empty audio class description.
