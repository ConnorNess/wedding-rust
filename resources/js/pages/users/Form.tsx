import { Form, Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import AccountNav from '../../components/account-nav';
import AccessControls from '../../components/access-controls';

type Account = { id: number; name: string; email: string | null; role: string; access_status: string };
const roles = [
    ['betrothed', 'Betrothed'],
    ['chief_attendant', 'Chief attendant'],
    ['wedding_party', 'Wedding party'],
    ['guest', 'Guest'],
];

export default function UserForm({ account }: { account: Account | null }) {
    const editing = account !== null;
    const [role, setRole] = useState(account?.role ?? 'guest');
    const { status } = usePage<{ status: string | null }>().props;
    useEffect(() => {
        setRole(account?.role ?? 'guest');
    }, [account?.id, account?.role]);
    const roleChanged = editing && role !== account.role;
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-12 text-zinc-900">
            <div className="mx-auto max-w-2xl">
                <AccountNav />
                <h1 className="mt-10 text-3xl font-semibold">{editing ? 'Edit user' : 'Create user'}</h1>
                <p className="mt-3 text-zinc-600">
                    Create a person, then share their personal access or account setup link.
                </p>
                {account && <p className="mt-3 text-sm text-zinc-600">Access: {account.access_status}</p>}
                {status && (
                    <p role="status" className="mt-4 text-sm text-green-800">
                        {status}
                    </p>
                )}
                <Form
                    action={editing ? `/users/${account.id}` : '/users'}
                    method={editing ? 'put' : 'post'}
                    className="mt-8 flex flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            {[
                                {
                                    name: 'name',
                                    label: 'Name',
                                    type: 'text',
                                    value: account?.name ?? '',
                                    autoComplete: 'name',
                                },
                                {
                                    name: 'email',
                                    label: 'Email address (optional)',
                                    type: 'email',
                                    value: account?.email ?? '',
                                    autoComplete: 'off',
                                },
                            ].map((field) => (
                                <label key={field.name} className="flex flex-col gap-2">
                                    {field.label}
                                    <input
                                        name={field.name}
                                        type={field.type}
                                        defaultValue={field.value}
                                        autoComplete={field.autoComplete}
                                        maxLength={255}
                                        required={field.name === 'name'}
                                        className="rounded-lg border border-zinc-300 bg-white p-3"
                                        aria-invalid={!!errors[field.name]}
                                        aria-describedby={errors[field.name] ? `${field.name}-error` : undefined}
                                    />
                                    {errors[field.name] && (
                                        <span id={`${field.name}-error`} role="alert" className="text-sm text-red-700">
                                            {errors[field.name]}
                                        </span>
                                    )}
                                </label>
                            ))}
                            <label className="flex flex-col gap-2">
                                Role
                                <select
                                    name="role"
                                    value={role}
                                    onChange={(event) => setRole(event.target.value)}
                                    required
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-invalid={!!errors.role}
                                    aria-describedby={errors.role ? 'role-error' : undefined}
                                >
                                    {roles.map(([value, label]) => (
                                        <option key={value} value={value}>
                                            {label}
                                        </option>
                                    ))}
                                </select>
                                {errors.role && (
                                    <span id="role-error" role="alert" className="text-sm text-red-700">
                                        {errors.role}
                                    </span>
                                )}
                            </label>
                            {roleChanged && (
                                <div className="rounded-lg bg-amber-50 p-4 text-sm">
                                    <p>
                                        Changing roles signs out all of this person's sessions. Switching between Guest
                                        and another role also replaces their sign-in method. This includes your own
                                        session if you are editing yourself.
                                    </p>
                                    <label className="mt-3 flex items-start gap-2">
                                        <input
                                            type="checkbox"
                                            name="confirm_access_change"
                                            value="1"
                                            required
                                            className="mt-1"
                                        />
                                        I confirm this role and access change.
                                    </label>
                                    {errors.confirm_access_change && (
                                        <p role="alert" className="mt-2 text-red-700">
                                            {errors.confirm_access_change}
                                        </p>
                                    )}
                                </div>
                            )}
                            <div className="flex items-center gap-5">
                                <button
                                    disabled={processing}
                                    className="rounded-lg bg-zinc-900 px-5 py-3 font-medium text-white disabled:opacity-50"
                                >
                                    {processing ? 'Saving…' : editing ? 'Save changes' : 'Create user'}
                                </button>
                                <Link href="/users" className="text-sm underline">
                                    Cancel
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
                {account && <AccessControls accountId={account.id} />}
            </div>
        </main>
    );
}
