---
title: "statistics"
path: /documentation/foundation/nsconnection/statistics-c.property
url: https://developer.apple.com/documentation/foundation/nsconnection/statistics-c.property
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# statistics

*Instance Property*

A dictionary containing various statistics for the receiver.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (copy, readonly) NSDictionary<NSString *,NSNumber *> * statistics;
```

## Discussion

An `NSDictionary` object containing various statistics for the receiver, such as the number of vended objects, the number of requests and replies, and so on.

The statistics dictionary should be used only for debugging purposes.
