---
title: "AVPlaybackUserInterfaceContentMetadata.VideoProperties"
path: /documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct/videoproperties-swift.struct
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct/videoproperties-swift.struct
kind: struct
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceContentMetadata.VideoProperties

*Structure*

Properties specific to video content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
struct VideoProperties
```

## Overview

The presence of a `VideoProperties` instance indicates the content contains video. Use [`AVPlaybackUserInterfaceContentMetadata.VideoProperties`](videoproperties-swift.struct.md) to provide the natural presentation size for video content.

## Topics

### Initializers

- [`init(presentationSize:)`](videoproperties-swift.struct/init(presentationsize_)~6173fd.md) — Creates a new video properties instance.

### Instance Properties

- [`presentationSize`](videoproperties-swift.struct/presentationsize.md) — The natural pixel dimensions of the video content, used for aspect ratio calculations and layout.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
