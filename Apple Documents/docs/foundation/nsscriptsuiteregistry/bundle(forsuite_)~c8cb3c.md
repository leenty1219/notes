---
title: "bundle(forSuite:)"
path: /documentation/foundation/nsscriptsuiteregistry/bundle(forsuite:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/bundle(forsuite:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# bundle(forSuite:)

*Instance Method*

Returns the bundle containing the suite-definition property list (extension `.scriptSuite`) identified by `suiteName`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func bundle(forSuite suiteName: String) -> Bundle?
```

## See Also

### Getting Other Suite Information

- [`aeteResource(_:)`](aeteresource(__)~1b98fb.md) — Returns an `NSData` object that contains data in `'aete'` resource format describing the scriptability information currently known to the application.
- [`appleEventCode(forSuite:)`](appleeventcode(forsuite_)~a03e57.md) — Returns the Apple event code associated with the suite named `suiteName`, such as `‘core’` for the Core suite.
