---
title: "CFStringIsHyphenationAvailableForLocale(_:)"
path: /documentation/corefoundation/cfstringishyphenationavailableforlocale(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringishyphenationavailableforlocale(_:)
kind: func
module: Core Foundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFStringIsHyphenationAvailableForLocale(_:)

*Function*

Returns a Boolean value that indicates whether hyphenation data is available.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFStringIsHyphenationAvailableForLocale(_ locale: CFLocale!) -> Bool
```

## Parameters

- `locale`: A valid locale that specifies which language’s hyphenation conventions to use. Hyphenation data is not available for all locales.

## See Also

### Working With Hyphenation

- [`CFStringGetHyphenationLocationBeforeIndex(_:_:_:_:_:_:)`](cfstringgethyphenationlocationbeforeindex(____________)~560cfa.md) — Retrieve the first potential hyphenation location found before the specified location.
