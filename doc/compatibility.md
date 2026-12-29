# Compatibility checks

## Floating-point values

The Vitest suite reads [numeric-vectors.json](https://github.com/loumalouomega/KKSS-Common/blob/master/study/numeric-vectors.json). Inputs and results are strings because JSON loses the sign of zero and cannot represent infinity or NaN as numbers. Decode each string with `Number` and compare the result with `Object.is` semantics.

| Operation | Input | Expected result | Why it matters |
| --- | --- | --- | --- |
| Round | −0.5 | −0 | A mesh key may intentionally normalize zero, while a field calculation can preserve its sign. |
| Minimum | +0, −0 | −0 | Taking the first equal operand would depend on input order. |
| Maximum | −0, +0 | +0 | The sign rule differs from minimum. |
| Hypotenuse | 1e300, 1e300, 0 | A finite length | Squaring before scaling can overflow. |
| Hypotenuse | NaN, +∞, 0 | +∞ | Infinity takes precedence in JavaScript. |

Vitest compares the reference results with both JavaScript and the compiled Wasm functions. A separate suite checks malformed offsets, non-finite inputs, memory growth and output ownership across repeated calls.

## Signed area

A counterclockwise rectangle with corners (0,0), (4,0), (4,2) and (0,2) has area 8. Both KKSS workflow helpers return 16 because they compute twice the signed area. CAD and the two section helpers return 8. Reverse the order to get −16 and −8 respectively.

The geometry probe checks seven rings in six functions. Preserve input order and coordinate conventions when comparing results. A section sketch uses local (z, y) coordinates in millimetres. Swapping the two coordinates reverses the sign.

## Boundary selection

On that rectangle the point (4,1) lies on the right edge. Mesh lasso selection includes it. CAD loop nesting and both section meshers exclude it. At (2,2) on the top edge all four exclude it. The difference matters when a selection follows a mesh edge.

When changing a classifier, check horizontal edges, vertical edges and vertices separately. Keep the existing behavior for each consumer until an intentional change has been reviewed.
