---
title: "NSAppleEventManagerWillProcessFirstEvent"
path: /documentation/foundation/nsnotification/name-swift.struct/nsappleeventmanagerwillprocessfirstevent
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsappleeventmanagerwillprocessfirstevent
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAppleEventManagerWillProcessFirstEvent

*Type Property*

Posted by `NSAppleEventManager` before it first dispatches an Apple event. Your application can use this notification to avoid registering any Apple event handlers until the first time at which they may be needed.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static let NSAppleEventManagerWillProcessFirstEvent: NSNotification.Name
```

## Discussion

The notification object is the `NSAppleEventManager`. This notification does not contain a `userInfo` dictionary.

## See Also

### Foundation

- [`NSUbiquityIdentityDidChange`](nsubiquityidentitydidchange.md) — Sent after the iCloud (“ubiquity”) identity has changed.
- [`NSUndoManagerCheckpoint`](nsundomanagercheckpoint.md) — Posted whenever an undo manager opens or closes an undo group (except when it opens a top-level group) and when checking the redo stack.
- [`NSUndoManagerDidCloseUndoGroup`](nsundomanagerdidcloseundogroup.md) — Posted after an undo manager closes an undo group.
- [`NSUndoManagerDidOpenUndoGroup`](nsundomanagerdidopenundogroup.md) — Posted whenever an undo manager opens an undo group.
- [`NSUndoManagerDidRedoChange`](nsundomanagerdidredochange.md) — Posted just after an undo manager performs a redo operation.
- [`NSUndoManagerDidUndoChange`](nsundomanagerdidundochange.md) — Posted just after an undo manager performs an undo operation.
- [`NSUndoManagerWillCloseUndoGroup`](nsundomanagerwillcloseundogroup.md) — Posted before an undo manager closes an undo group.
- [`NSUndoManagerWillRedoChange`](nsundomanagerwillredochange.md) — Posted just before an undo manager performs a redo operation.
- [`NSUndoManagerWillUndoChange`](nsundomanagerwillundochange.md) — Posted just before an undo manager performs an undo operation.
- [`NSWillBecomeMultiThreaded`](nswillbecomemultithreaded.md) — Posted when the first thread is detached from the current thread. The `NSThread` class posts this notification at most once—the first time a thread is detached using [`detachNewThreadSelector(_:toTarget:with:)`](../../thread/detachnewthr... *(deprecated)*
- [`NSBundleResourceRequestLowDiskSpace`](nsbundleresourcerequestlowdiskspace.md) — Posted after the system detects that the amount of available disk space is getting low. The notification is posted to the default notification center. *(deprecated)*
- [`NSCalendarDayChanged`](nscalendardaychanged.md) — A notification that is posted whenever the calendar day of the system changes, as determined by the system calendar, locale, and time zone.
- [`NSDidBecomeSingleThreaded`](nsdidbecomesinglethreaded.md) — Not implemented. *(deprecated)*
- [`NSExtensionHostDidBecomeActive`](nsextensionhostdidbecomeactive.md) — Posted when the extension’s host app moves from the inactive to the active state.
- [`NSExtensionHostDidEnterBackground`](nsextensionhostdidenterbackground.md) — Posted when the extension’s host app begins running in the background.
