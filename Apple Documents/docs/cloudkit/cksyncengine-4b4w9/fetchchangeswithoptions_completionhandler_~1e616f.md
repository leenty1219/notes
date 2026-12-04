---
title: "fetchChangesWithOptions:completionHandler:"
path: /documentation/cloudkit/cksyncengine-4b4w9/fetchchangeswithoptions:completionhandler:
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-4b4w9/fetchchangeswithoptions:completionhandler:
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# fetchChangesWithOptions:completionHandler:

*Instance Method*

Fetches pending remote changes from the server using the specified options.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (void) fetchChangesWithOptions:(CKSyncEngineFetchChangesOptions *) options completionHandler:(void (^)(NSError *error)) completionHandler;
```

## Parameters

- `options`: The options to use when fetching changes. For more information, see [`CKSyncEngineFetchChangesOptions`](../cksyncenginefetchchangesoptions.md).
- `completionHandler`: The block to execute when the fetch completes.

## Discussion

If the fetch fails, the completion handler’s `error` parameter is an object that describes that failure; otherwise, it’s `nil`.

Use this method to request the sync engine immediately fetches all pending remote changes before your app continues. This isn’t necessary in normal use, as the engine automatically syncs your app’s records. It is useful, however, in scenarios where you require more control over sync, such as pull-to-refresh or unit tests.

> **Note**
>
> The sync engine invokes the completion handler only after your sync delegate finishes processing all related fetch events.

## See Also

### Invoking manual sync operations

- [`fetchChangesWithCompletionHandler:`](fetchchangeswithcompletionhandler_~014233.md) — Fetches pending remote changes from the server.
- [`CKSyncEngineFetchChangesOptions`](../cksyncenginefetchchangesoptions.md) — A set of options to use with a fetch operation.
- [`sendChangesWithCompletionHandler:`](sendchangeswithcompletionhandler_~6977cd.md) — Sends pending local changes to the server.
- [`sendChangesWithOptions:completionHandler:`](sendchangeswithoptions_completionhandler_~9bf3aa.md) — Sends pending local changes to the server using the specified options.
- [`CKSyncEngineSendChangesOptions`](../cksyncenginesendchangesoptions.md) — A set of options to use with a send operation.
