export const MAX_CAPTURE_BYTES = 200 * 1024 * 1024;
export function isMarkedSecret(types) {
    const secrets = ['x-kde-passwordManagerHint', 'application/x-kde-passwordManagerHint', 'application/x-keepassxc'];
    return types.some(type => secrets.includes(type));
}

export function capturePlan(types) {
    if (isMarkedSecret(types)) return null;
    const image = ['image/png', 'image/jpeg'].find(type => types.includes(type));
    if (image) return {source: image, mime: image};
    const source = ['text/plain;charset=utf-8', 'text/plain;charset=UTF-8', 'UTF8_STRING', 'text/plain'].find(type => types.includes(type));
    return source ? {source, mime: 'text/plain'} : null;
}
export function fitsCaptureBudget(size, pending, readBudget = MAX_CAPTURE_BYTES) {
    return Number.isSafeInteger(size) && Number.isSafeInteger(pending) && size >= 0 && pending >= 0 && size <= readBudget && size + pending <= MAX_CAPTURE_BYTES;
}
