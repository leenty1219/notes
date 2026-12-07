---
title: "orthography"
path: /documentation/foundation/nstextcheckingresult/checkingtype/orthography
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/checkingtype/orthography
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orthography

*Type Property*

Attempts to identify the language

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var orthography: NSTextCheckingResult.CheckingType { get }
```

## See Also

### Constants

- [`spelling`](spelling.md) — Checks spelling.
- [`grammar`](grammar.md) — Checks grammar.
- [`date`](date.md) — Attempts to locate dates.
- [`address`](address.md) — Attempts to locate addresses.
- [`link`](link.md) — Attempts to locate URL links.
- [`quote`](quote.md) — Replaces quotes with smart quotes.
- [`dash`](dash.md) — Replaces dashes with em-dashes.
- [`replacement`](replacement.md) — Replaces characters such as (c) with the appropriate symbol (in this case ©).
- [`correction`](correction.md) — Performs autocorrection on misspelled words.
- [`regularExpression`](regularexpression.md) — Matches a regular expression.
- [`phoneNumber`](phonenumber.md) — Matches a phone number.
- [`transitInformation`](transitinformation.md) — Matches a transit information, for example, flight information.
