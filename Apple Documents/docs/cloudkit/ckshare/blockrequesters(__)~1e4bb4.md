---
title: "blockRequesters(_:)"
path: /documentation/cloudkit/ckshare/blockrequesters(_:)
url: https://developer.apple.com/documentation/cloudkit/ckshare/blockrequesters(_:)
kind: method
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# blockRequesters(_:)

*Instance Method*

Blocks specified users from requesting access to this share.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func blockRequesters(_ requesters: [CKShare.AccessRequester])
```

## Parameters

- `requesters`: An array of [`CKShare.AccessRequester`](accessrequester.md) objects to block.

## Discussion

Blocking prevents users from submitting future access requests and removes existing participants from the share. Blocked requesters appear in the [`blockedIdentities`](blockedidentities.md) array.

To persist this change, save the share to the server after calling this method.

Only the share owner or an administrator can invoke this method. Attempts by other participants result in an exception.
