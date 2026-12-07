---
title: "initWithScope:"
path: /documentation/cloudkit/cksyncenginefetchchangesoptions/initwithscope:
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchchangesoptions/initwithscope:
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithScope:

*Instance Method*

Initializes a set of options with the specific scope.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithScope:(CKSyncEngineFetchChangesScope *) scope;
```

## Discussion

If you provide a `nil` scope, the default scope is used. The default scope includes everything.
