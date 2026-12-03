import { Form, Link, usePage } from '@inertiajs/react';

export default function AccountNav() {
    const { user } = usePage<{ user: { name: string; role: string } | null }>().props;

    return (
        <nav aria-label="Account" className="flex flex-wrap items-center gap-4 text-sm">
            <Link href="/" className="underline">
                Home
            </Link>
            {user ? (
                <>
                    <span>Signed in as {user.name}</span>
                    {(user.role === 'admin' || user.role === 'betrothed') && (
                        <Link href="/users" className="underline">
                            Users
                        </Link>
                    )}
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button disabled={processing} className="underline disabled:opacity-50">
                                Sign out
                            </button>
                        )}
                    </Form>
                </>
            ) : (
                <Link href="/login" className="underline">
                    Sign in
                </Link>
            )}
        </nav>
    );
}
