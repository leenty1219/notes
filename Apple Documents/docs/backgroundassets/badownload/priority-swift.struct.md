---
title: "BADownload.Priority"
path: /documentation/backgroundassets/badownload/priority-swift.struct
url: https://developer.apple.com/documentation/backgroundassets/badownload/priority-swift.struct
kind: struct
module: Background Assets
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# BADownload.Priority

*Structure*

A type that determines the execution priority of a scheduled asset download.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct Priority
```

## Overview

Use [`BADownload.Priority`](priority-swift.struct.md) to assign an app-specific priority to a download or group of downloads. The system processes downloads with a higher priority before those with a lower priority, no matter what order you schedule them in.

## Topics

### Creating a priority

- [`init(_:)`](priority-swift.struct/init(__)~00a2b9.md) — Creates a priority using the specified integer value.
- [`init(rawValue:)`](priority-swift.struct/init(rawvalue_)~856649.md) — Creates a priority using the specified raw value.

### Getting system priorities

- [`default`](priority-swift.struct/default.md) — The default execution priority.
- [`min`](priority-swift.struct/min.md) — The lowest execution priority.
- [`max`](priority-swift.struct/max.md) — The highest execution priority.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the priority

- [`isEssential`](isessential.md)
- [`priority`](priority-swift.property.md) — The download’s execution priority.
