---
title: "Publisher Operators"
path: /documentation/combine/publishers-sequence-publisher-operators
url: https://developer.apple.com/documentation/combine/publishers-sequence-publisher-operators
kind: collectionGroup
module: Combine
---

# Publisher Operators

*API Collection*

Methods that create downstream publishers or subscribers to act on the elements they receive.

## Topics

### Mapping elements

- [`map(_:)`](publishers/sequence/map(__)~d86dda.md)
- [`scan(_:_:)`](publishers/sequence/scan(____)~29fb9b.md)
- [`setFailureType(to:)`](publishers/sequence/setfailuretype(to_)~5ac4f4.md)
- [`replaceNil(with:)`](publishers/sequence/replacenil(with_)~e6414f.md)

### Filtering elements

- [`filter(_:)`](publishers/sequence/filter(__)~1c174b.md)
- [`compactMap(_:)`](publishers/sequence/compactmap(__)~a27cf7.md)
- [`removeDuplicates()`](publishers/sequence/removeduplicates().md)

### Reducing elements

- [`collect()`](publishers/sequence/collect().md)
- [`ignoreOutput()`](publishers/sequence/ignoreoutput().md)
- [`reduce(_:_:)`](publishers/sequence/reduce(____)~6df4b1.md)
- [`tryReduce(_:_:)`](publishers/sequence/tryreduce(____)~f11046.md)

### Applying mathematical operations on elements

- [`count()`](publishers/sequence/count()-5rrw2.md)
- [`count()`](publishers/sequence/count()-5hb52.md)
- [`count()`](publishers/sequence/count()-b8ct.md)
- [`max()`](publishers/sequence/max().md)
- [`max(by:)`](publishers/sequence/max(by_)~05d9c8.md)
- [`min()`](publishers/sequence/min().md)
- [`min(by:)`](publishers/sequence/min(by_)~c443e0.md)

### Applying matching criteria to elements

- [`contains(_:)`](publishers/sequence/contains(__)~6f3567.md)
- [`contains(where:)`](publishers/sequence/contains(where_)~646c7d.md)
- [`tryContains(where:)`](publishers/sequence/trycontains(where_)~87e183.md)
- [`allSatisfy(_:)`](publishers/sequence/allsatisfy(__)~9bf685.md)
- [`tryAllSatisfy(_:)`](publishers/sequence/tryallsatisfy(__)~24c15c.md)

### Applying sequence operations to elements

- [`dropFirst(_:)`](publishers/sequence/dropfirst(__)~dcd204.md)
- [`drop(while:)`](publishers/sequence/drop(while_)~ca523a.md)
- [`append(_:)`](publishers/sequence/append(__)-45rm8~0026a9.md)
- [`append(_:)`](publishers/sequence/append(__)-3dj6k~ed7d05.md)
- [`append(_:)`](publishers/sequence/append(__)-2knh4~bdbfc5.md)
- [`prepend(_:)`](publishers/sequence/prepend(__)-1r564~762ceb.md)
- [`prepend(_:)`](publishers/sequence/prepend(__)-71f7p~f3ef14.md)
- [`prepend(_:)`](publishers/sequence/prepend(__)-2ros1~461a48.md)
- [`prefix(_:)`](publishers/sequence/prefix(__)~0c90e3.md)
- [`prefix(while:)`](publishers/sequence/prefix(while_)~c1b423.md)

### Selecting specific elements

- [`first()`](publishers/sequence/first().md)
- [`first(where:)`](publishers/sequence/first(where_)~3ff63b.md)
- [`last()`](publishers/sequence/last().md)
- [`last(where:)`](publishers/sequence/last(where_)~abb9e2.md)
- [`output(at:)`](publishers/sequence/output(at_)-3r7zo~14d55f.md)
- [`output(at:)`](publishers/sequence/output(at_)-9kto7~c39a47.md)
- [`output(in:)`](publishers/sequence/output(in_)-6g2zc~4fb448.md)
- [`output(in:)`](publishers/sequence/output(in_)-8l6yw~5be50c.md)
