/** Deletes the offline copy of API answers (on sign-out, or when the
 * session ended), so nothing of the account stays on the device. */
export async function clearApiCache() {
	try {
		if ('caches' in window) await caches.delete('monnoly-api');
	} catch {
		/* not available */
	}
}
