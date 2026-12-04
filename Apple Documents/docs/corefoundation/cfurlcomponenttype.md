---
title: "CFURLComponentType"
path: /documentation/corefoundation/cfurlcomponenttype
url: https://developer.apple.com/documentation/corefoundation/cfurlcomponenttype
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLComponentType

*Enumeration*

The types of components in a URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFURLComponentType
```

## Overview

These constants are used by the [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) function.

## Topics

### Constants

- [`CFURLComponentType.scheme`](cfurlcomponenttype/scheme.md) — The URL’s scheme.
- [`CFURLComponentType.netLocation`](cfurlcomponenttype/netlocation.md) — The URL’s network location.
- [`CFURLComponentType.path`](cfurlcomponenttype/path.md) — The URL’s path component.
- [`CFURLComponentType.resourceSpecifier`](cfurlcomponenttype/resourcespecifier.md) — The URL’s resource specifier.
- [`CFURLComponentType.user`](cfurlcomponenttype/user.md) — The URL’s user.
- [`CFURLComponentType.password`](cfurlcomponenttype/password.md) — The user’s password.
- [`CFURLComponentType.userInfo`](cfurlcomponenttype/userinfo.md) — The user’s information.
- [`CFURLComponentType.host`](cfurlcomponenttype/host.md) — The URL’s host.
- [`CFURLComponentType.port`](cfurlcomponenttype/port.md) — The URL’s port.
- [`CFURLComponentType.parameterString`](cfurlcomponenttype/parameterstring.md) — The URL’s parameter string.
- [`CFURLComponentType.query`](cfurlcomponenttype/query.md) — The URL’s query.
- [`CFURLComponentType.fragment`](cfurlcomponenttype/fragment.md) — The URL’s fragment.

### Initializers

- [`init(rawValue:)`](cfurlcomponenttype/init(rawvalue_)~856649.md)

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

- [`CFURLPathStyle`](cfurlpathstyle.md) — Options you can use to determine how CFURL functions parse a file system path name.
