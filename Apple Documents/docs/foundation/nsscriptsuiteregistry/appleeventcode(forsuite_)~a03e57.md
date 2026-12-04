---
title: "appleEventCode(forSuite:)"
path: /documentation/foundation/nsscriptsuiteregistry/appleeventcode(forsuite:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/appleeventcode(forsuite:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEventCode(forSuite:)

*Instance Method*

Returns the Apple event code associated with the suite named `suiteName`, such as `‘core’` for the Core suite.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func appleEventCode(forSuite suiteName: String) -> FourCharCode
```

## See Also

### Related Documentation

- [`suite(forAppleEventCode:)`](suite(forappleeventcode_)~509235.md) — Returns the name of the suite definition associated with the given four-character Apple event code, `code`.

### Getting Other Suite Information

- [`aeteResource(_:)`](aeteresource(__)~1b98fb.md) — Returns an `NSData` object that contains data in `'aete'` resource format describing the scriptability information currently known to the application.
- [`bundle(forSuite:)`](bundle(forsuite_)~c8cb3c.md) — Returns the bundle containing the suite-definition property list (extension `.scriptSuite`) identified by `suiteName`.
