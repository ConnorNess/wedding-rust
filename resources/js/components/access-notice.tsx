import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

export default function AccessNotice({ guest }: { guest: boolean }) {
    const { access } = usePage().flash;
    const [link, setLink] = useState('');
    const [copied, setCopied] = useState(false);
    useEffect(() => {
        setCopied(false);
        setLink(
            typeof access === 'string' ? `${window.location.origin}/${guest ? 'access' : 'activate'}#${access}` : '',
        );
    }, [access, guest]);
    if (typeof access !== 'string') return null;
    async function copy() {
        try {
            await navigator.clipboard.writeText(link);
            setCopied(true);
        } catch {
            setCopied(false);
        }
    }
    return (
        <section aria-label="New account access" className="mt-6 rounded-xl border border-green-200 bg-green-50 p-5">
            <h2 className="font-semibold">{guest ? 'Guest access is ready' : 'Account setup is ready'}</h2>
            <p className="mt-2 text-sm">Save and share this link before leaving this page. It is shown only once.</p>
            <p className="mt-2 text-sm">
                {guest
                    ? 'This personal link can be reused until a wedding organiser replaces or revokes it.'
                    : 'This setup link works once and expires in seven days.'}
            </p>
            <label className="mt-4 flex flex-col gap-2 text-sm">
                {guest ? 'Guest access link' : 'Setup link'}
                <input
                    readOnly
                    value={link}
                    onFocus={(event) => event.target.select()}
                    className="w-full rounded border border-green-300 bg-white p-3"
                />
            </label>
            {guest && <p className="mt-3 font-mono text-sm">Code: {access.match(/.{1,4}/g)?.join('-')}</p>}
            <button
                type="button"
                onClick={() => void copy()}
                disabled={!link}
                className="mt-4 rounded bg-zinc-900 px-4 py-2 text-sm text-white"
            >
                {copied ? 'Copied' : 'Copy link'}
            </button>
            <span role="status" className="sr-only">
                {copied ? 'Link copied' : ''}
            </span>
        </section>
    );
}
