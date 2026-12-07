---
title: "locale"
path: /documentation/foundation/personnamecomponentsformatter/locale
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

Specifies the locale to format names.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale! { get set }
```

## Discussion

Defaults to `autoupdatingCurrentLocale`. Also resets to `autoupdatingCurrentLocale` on assignment of `nil`.
