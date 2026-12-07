---
title: "CFURLBookmarkCreationOptions"
path: /documentation/corefoundation/cfurlbookmarkcreationoptions
url: https://developer.apple.com/documentation/corefoundation/cfurlbookmarkcreationoptions
kind: struct
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLBookmarkCreationOptions

*Structure*

Type for bookmark data creation options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CFURLBookmarkCreationOptions
```

## Overview

See [Bookmark Data Creation Options](bookmark-data-creation-options.md) for possible values.

## Topics

### Initializers

- [`init(rawValue:)`](cfurlbookmarkcreationoptions/init(rawvalue_)~856649.md)

### Type Properties

- [`minimalBookmarkMask`](cfurlbookmarkcreationoptions/minimalbookmarkmask.md) — Specifies that an alias created with the bookmark data be created with minimal information, which may make it smaller but still able to resolve in certain ways.
- [`preferFileIDResolutionMask`](cfurlbookmarkcreationoptions/preferfileidresolutionmask.md) — Specifies that an alias created with the bookmark data prefers resolving with its embedded file ID. *(deprecated)*
- [`securityScopeAllowOnlyReadAccess`](cfurlbookmarkcreationoptions/securityscopeallowonlyreadaccess.md) — When combined with the [`withSecurityScope`](cfurlbookmarkcreationoptions/withsecurityscope.md) option, specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read-only a...
- [`suitableForBookmarkFile`](cfurlbookmarkcreationoptions/suitableforbookmarkfile.md) — Specifies that the bookmark data include properties required to create Finder alias files.
- [`withSecurityScope`](cfurlbookmarkcreationoptions/withsecurityscope.md) — Specifies that you want to create a security-scoped bookmark that, when resolved, provides a security-scoped URL allowing read/write access to a file-system resource; for use in an app that adopts App Sandbox.
- [`withoutImplicitSecurityScope`](cfurlbookmarkcreationoptions/withoutimplicitsecurityscope.md)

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

- [`CFURLBookmarkFileCreationOptions`](cfurlbookmarkfilecreationoptions.md) — Type for bookmark file creation options.
- [`CFURLBookmarkResolutionOptions`](cfurlbookmarkresolutionoptions.md) — Type for bookmark data resolution options.
