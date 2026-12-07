---
title: "atomic"
path: /documentation/foundation/filewrapper/writingoptions/atomic
url: https://developer.apple.com/documentation/foundation/filewrapper/writingoptions/atomic
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# atomic

*Type Property*

Whether writing is done atomically.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var atomic: FileWrapper.WritingOptions { get }
```

## Discussion

You can use this option to ensure that, when overwriting a file package, the overwriting either completely succeeds or completely fails, with no possibility of leaving the file package in an inconsistent state. Because this option causes additional I/O, you shouldn’t use it unnecessarily. For example, don’t use this option in an override of `-[NSDocument` [`write(to:ofType:)`](../../../appkit/nsdocument/write(to_oftype_)~c01804.md)`]`, because `NSDocument` safe-saving is already done atomically.

## See Also

### Constants

- [`withNameUpdating`](withnameupdating.md) — Whether descendant file wrappers’[`filename`](../filename.md) properties are set if the writing succeeds.
