export type Me = {
	id: number;
	name: string;
	is_organizer: boolean;
	wish: string;
	ready: boolean;
	viewed: boolean;
	drawn: boolean;
	participants: number;
	ready_count: number;
};

export type Assignment = {
	receiver_name: string;
	receiver_wish: string;
};

export type Participant = {
	id: number;
	name: string;
	is_organizer: boolean;
	ready: boolean;
	has_wish: boolean;
	viewed_at: string | null;
};

export type Status = {
	drawn_at: string | null;
	registration_open: boolean;
	ready_count: number;
	viewed_count: number;
	participants: Participant[];
};

export class ApiError extends Error {
	status: number;
	constructor(status: number, message: string) {
		super(message);
		this.status = status;
	}
}

async function request<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
	const res = await fetch(`/api${path}`, {
		method,
		headers: body === undefined ? {} : { 'content-type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body)
	});

	if (!res.ok) {
		let message = res.statusText;
		try {
			message = (await res.json()).error ?? message;
		} catch {
			/* response had no JSON body */
		}
		throw new ApiError(res.status, message);
	}
	return res.status === 204 ? (undefined as T) : ((await res.json()) as T);
}

export const api = {
	me: () => request<Me>('/me'),
	login: (name: string, password: string) => request('/login', 'POST', { name, password }),
	register: (name: string, password: string) => request('/register', 'POST', { name, password }),
	logout: () => request('/logout', 'POST', {}),
	setWish: (wish: string) => request('/me/wish', 'PUT', { wish }),
	setReady: (ready: boolean) => request('/me/ready', 'POST', { ready }),
	assignment: () => request<Assignment>('/me/assignment'),
	status: () => request<Status>('/admin/status'),
	draw: () => request('/admin/draw', 'POST', {}),
	reset: () => request('/admin/reset', 'POST', { confirm: true }),
	setRegistration: (open: boolean) => request('/admin/registration', 'POST', { open }),
	removeParticipant: (id: number) => request(`/admin/participants/${id}`, 'DELETE')
};
