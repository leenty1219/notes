---
title: "CFURLBookmarkResolutionOptions"
path: /documentation/corefoundation/cfurlbookmarkresolutionoptions
url: https://developer.apple.com/documentation/corefoundation/cfurlbookmarkresolutionoptions
kind: struct
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLBookmarkResolutionOptions

*Structure*

Type for bookmark data resolution options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CFURLBookmarkResolutionOptions
```

## Overview

See [Bookmark Data Resolution Options](bookmark-data-resolution-options.md) for possible values.

## Topics

### Initializers

- [`init(rawValue:)`](cfurlbookmarkresolutionoptions/init(rawvalue_)~856649.md)

### Type Properties

- [`cfBookmarkResolutionWithoutMountingMask`](cfurlbookmarkresolutionoptions/cfbookmarkresolutionwithoutmountingmask.md) — Specifies that no volume should be mounted during resolution of the bookmark data.
- [`cfBookmarkResolutionWithoutUIMask`](cfurlbookmarkresolutionoptions/cfbookmarkresolutionwithoutuimask.md) — Specifies that no UI feedback accompany resolution of the bookmark data.
- [`cfurlBookmarkResolutionWithSecurityScope`](cfurlbookmarkresolutionoptions/cfurlbookmarkresolutionwithsecurityscope.md) — Specifies that the security scope, applied to the bookmark when it was created, should be used during resolution of the bookmark data.
- [`cfurlBookmarkResolutionWithoutImplicitStartAccessing`](cfurlbookmarkresolutionoptions/cfurlbookmarkresolutionwithoutimplicitstartaccessing.md)
- [`cfurlBookmarkResolutionWithoutMountingMask`](cfurlbookmarkresolutionoptions/cfurlbookmarkresolutionwithoutmountingmask.md)
- [`cfurlBookmarkResolutionWithoutUIMask`](cfurlbookmarkresolutionoptions/cfurlbookmarkresolutionwithoutuimask.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Bookmark Data Types

- [`CFURLBookmarkCreationOptions`](cfurlbookmarkcreationoptions.md) — Type for bookmark data creation options.
- [`CFURLBookmarkFileCreationOptions`](cfurlbookmarkfilecreationoptions.md) — Type for bookmark file creation options.
