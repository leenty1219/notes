---
title: "error"
path: /documentation/cloudkit/cksyncenginedidfetchrecordzonechangesevent/error
url: https://developer.apple.com/documentation/cloudkit/cksyncenginedidfetchrecordzonechangesevent/error
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# error

*Instance Property*

An error that describes the cause of a failed fetch operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly, nullable) NSError * error;
```

## Discussion

A `nil` value indicates a successful fetch.
