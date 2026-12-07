---
title: "knownTimeZoneIdentifiers"
path: /documentation/foundation/timezone/knowntimezoneidentifiers
url: https://developer.apple.com/documentation/foundation/timezone/knowntimezoneidentifiers
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# knownTimeZoneIdentifiers

*Type Property*

Returns an array of strings listing the identifier of all the time zones known to the system.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var knownTimeZoneIdentifiers: [String] { get }
```

## See Also

### Creating a Time Zone

- [`init(secondsFromGMT:)`](init(secondsfromgmt_)~7aed42.md) — Returns a time zone initialized with a specific number of seconds from GMT.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns the mapping of abbreviations to time zone identifiers.
