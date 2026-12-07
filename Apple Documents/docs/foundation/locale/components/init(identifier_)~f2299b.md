---
title: "init(identifier:)"
path: /documentation/foundation/locale/components/init(identifier:)
url: https://developer.apple.com/documentation/foundation/locale/components/init(identifier:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(identifier:)

*Initializer*

Creates a locale components instance with the specified identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(identifier: String)
```

## Parameters

- `identifier`: A BCP-47 language identifier such as `en-u-nu-thai-ca-buddhist` or an ICU-style identifier such as `en@calendar=buddhist;numbers=thai`.

## See Also

### Creating a locale components instance

- [`init(languageCode:script:languageRegion:)`](init(languagecode_script_languageregion_)~2a79cc.md) — Creates a locale components instance with the specified language code, script, and region identifier.
- [`init(locale:)`](init(locale_)~cee67c.md) — Creates a language components instance from an existing locale.
