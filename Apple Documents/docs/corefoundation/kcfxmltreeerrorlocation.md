---
title: "kCFXMLTreeErrorLocation"
path: /documentation/corefoundation/kcfxmltreeerrorlocation
url: https://developer.apple.com/documentation/corefoundation/kcfxmltreeerrorlocation
kind: var
module: Core Foundation
platforms: "macOS"
---

# kCFXMLTreeErrorLocation

*Global Variable*

Dictionary key whose value is a CFNumber containing the byte location where the error was detected.

**Availability:** macOS

```swift
let kCFXMLTreeErrorLocation: CFString!
```

## See Also

### Constants

- [`kCFXMLTreeErrorDescription`](kcfxmltreeerrordescription.md) — Dictionary key whose value is a CFString containing a readable description of the error.
- [`kCFXMLTreeErrorLineNumber`](kcfxmltreeerrorlinenumber.md) — Dictionary key whose value is a CFNumber containing the line number where the error was detected. This may not be the line number where the actual XML error is located.
- [`kCFXMLTreeErrorStatusCode`](kcfxmltreeerrorstatuscode.md) — Dictionary key whose value is a CFNumber containing the error status code. See [`CFXMLParser`](cfxmlparser.md) for possible status code values.
