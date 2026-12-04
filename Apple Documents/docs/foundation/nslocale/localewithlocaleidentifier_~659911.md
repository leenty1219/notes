---
title: "localeWithLocaleIdentifier:"
path: /documentation/foundation/nslocale/localewithlocaleidentifier:
url: https://developer.apple.com/documentation/foundation/nslocale/localewithlocaleidentifier:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localeWithLocaleIdentifier:

*Type Method*

Returns a locale initialized using the given locale identifier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) localeWithLocaleIdentifier:(NSString *) ident;
```

## Parameters

- `ident`: The identifier for the new locale.

## Return Value

The initialized locale.

## See Also

### Initializing a Locale

- [`init(localeIdentifier:)`](init(localeidentifier_)~e2a442.md) — Initializes a locale using a given locale identifier.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a locale initialized from data in the given unarchiver.
