export function round(x: number): number;
export function min(a: number, b: number): number;
export function max(a: number, b: number): number;
export function hypot3(x: number, y: number, z: number): number;
/** Twice the signed area of each implicitly closed ring. Offsets count vertices. */
export function signedDoubleAreas(xy: Float64Array, ringOffsets: Uint32Array): Float64Array;
