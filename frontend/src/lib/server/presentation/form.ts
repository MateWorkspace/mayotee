export function form_string(form: FormData, name: string): string {
	const value = form.get(name);
	return typeof value === 'string' ? value.trim() : '';
}
export function form_int(form: FormData, name: string): number | null {
	const raw = form_string(form, name);
	if (raw === '') return null;
	const value = Number(raw);
	return Number.isInteger(value) ? value : null;
}
export function form_checked(form: FormData, name: string): boolean {
	return form.get(name) === 'on' || form.get(name) === 'true';
}
export function form_bool(form: FormData, name: string): boolean {
	return form.get(name) !== 'false';
}
