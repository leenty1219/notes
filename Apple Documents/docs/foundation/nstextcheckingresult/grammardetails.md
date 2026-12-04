---
title: "grammarDetails"
path: /documentation/foundation/nstextcheckingresult/grammardetails
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/grammardetails
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# grammarDetails

*Instance Property*

The details of a located grammatical type checking result.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var grammarDetails: [[String : Any]]? { get }
```

## Discussion

This array of strings is suitable for presenting to the user.

## See Also

### Text Checking Results for Grammar

- [`grammarCheckingResult(range:details:)`](grammarcheckingresult(range_details_)~b09fd7.md) — Creates and returns a text checking result with the specified array of grammatical errors.
