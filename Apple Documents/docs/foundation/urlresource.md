---
title: "URLResource"
path: /documentation/foundation/urlresource
url: https://developer.apple.com/documentation/foundation/urlresource
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URLResource

*Structure*

A resource located at a particular file URL within a bundle.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct URLResource
```

## Overview

This type is similar to [`LocalizedStringResource`](localizedstringresource.md) in its ability to provide access to a resource in a bundle, possibly from another process. Use the [`URL`](url.md) initializer [`init(resource:)`](url/init(resource_)~831e13.md) to resolve the resource.

## Topics

### Creating a URL resource

- [`init(name:subdirectory:locale:bundle:)`](urlresource/init(name_subdirectory_locale_bundle_)~b66915.md) — Creates a URL resource from the given bundle, name, and subdirectory, optionally specifying a locale.

### Accessing resource properties

- [`bundle`](urlresource/bundle.md) — The bundle containing the resource.
- [`name`](urlresource/name.md) — The name of the resource in the bundle.
- [`subdirectory`](urlresource/subdirectory.md) — The subdirectory, if any, of the resource.
- [`locale`](urlresource/locale.md) — The bundle containing the resource.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Localization

- [`Locale`](locale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`NSOrthography`](nsorthography.md) — A description of the linguistic content of natural language text, typically used for spelling and grammar checking.
- [`NSLocalizedString(_:tableName:bundle:value:comment:)`](nslocalizedstring(__tablename_bundle_value_comment_)~a138db.md) — Returns a localized string from a table that Xcode generates for you when exporting localizations.
- [`LocalizedStringResource`](localizedstringresource.md) — A reference to a localizable string, accessible from another process.
- [`CustomLocalizedStringResourceConvertible`](customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
