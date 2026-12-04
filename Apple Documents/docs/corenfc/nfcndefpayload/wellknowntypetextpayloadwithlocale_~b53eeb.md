---
title: "wellKnownTypeTextPayloadWithLocale:"
path: /documentation/corenfc/nfcndefpayload/wellknowntypetextpayloadwithlocale:
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/wellknowntypetextpayloadwithlocale:
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# wellKnownTypeTextPayloadWithLocale:

*Instance Method*

Returns the text of a valid Well Known Type Text payload.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (NSString *) wellKnownTypeTextPayloadWithLocale:(NSLocale **) locale;
```

## Return Value

A string containing the text when the payload is a Well Known Type Text; otherwise, `nil`.
