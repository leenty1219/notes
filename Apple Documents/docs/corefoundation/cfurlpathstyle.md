---
title: "CFURLPathStyle"
path: /documentation/corefoundation/cfurlpathstyle
url: https://developer.apple.com/documentation/corefoundation/cfurlpathstyle
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLPathStyle

*Enumeration*

Options you can use to determine how CFURL functions parse a file system path name.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFURLPathStyle
```

## Topics

### Constants

- [`CFURLPathStyle.cfurlposixPathStyle`](cfurlpathstyle/cfurlposixpathstyle.md) — Indicates a POSIX style path name. Components are slash delimited. A leading slash indicates an absolute path; a trailing slash is not significant.
- [`CFURLPathStyle.cfurlhfsPathStyle`](cfurlpathstyle/cfurlhfspathstyle.md) — Indicates a HFS style path name. Components are colon delimited. A leading colon indicates a relative path, otherwise the first path component denotes the volume. *(deprecated)*
- [`CFURLPathStyle.cfurlWindowsPathStyle`](cfurlpathstyle/cfurlwindowspathstyle.md) — Indicates a Windows style path name.

### Initializers

- [`init(rawValue:)`](cfurlpathstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Miscellaneous

- [`CFURLComponentType`](cfurlcomponenttype.md) — The types of components in a URL.
