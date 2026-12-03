import { lazy, Suspense, useEffect, useState } from 'react';
import AccountNav from '../components/account-nav';

const SectionContent = lazy(() => import('../components/section-content'));

const sections = [
    {
        title: 'Guest facing',
        cards: [
            'Welcome',
            'RSVP',
            'Wedding Details',
            'Travel and stay',
            'Schedule',
            'FAQs',
            'Gift Information',
            'Contact page',
            'Photo Sharing',
        ],
    },
    {
        title: 'Organizer',
        cards: [
            'Guest list',
            'Seating and tables',
            'Checklists',
            'Invoices',
            'Supplier management',
            'Timetable management',
            'Notifications',
        ],
    },
];

function sectionId(title: string) {
    return title.toLowerCase().replace(/\s+/g, '-');
}

export default function Welcome() {
    const [activeSection, setActiveSection] = useState<string | null>(null);

    useEffect(() => {
        const syncSection = () => {
            const id = window.location.hash.slice(1);
            const exists = sections.some((section) => section.cards.some((title) => sectionId(title) === id));
            setActiveSection(exists ? id : null);
        };

        syncSection();
        window.addEventListener('hashchange', syncSection);

        return () => window.removeEventListener('hashchange', syncSection);
    }, []);

    function toggleSection(id: string) {
        window.location.hash = activeSection === id ? 'overview' : id;
    }

    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900 sm:px-10">
            <div className="mx-auto max-w-6xl">
                <div className="mb-8">
                    <AccountNav />
                </div>
                <h1 className="text-4xl font-semibold tracking-tight">App title</h1>

                <div className="mt-10 flex flex-col gap-12">
                    {sections.map((section) => (
                        <section key={section.title}>
                            <h2 className="text-xl font-semibold tracking-tight">{section.title}</h2>

                            <div className="mt-5 grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
                                {section.cards.map((title) => {
                                    const id = sectionId(title);
                                    const expanded = activeSection === id;

                                    return (
                                        <article
                                            key={id}
                                            className={`rounded-xl border bg-white shadow-sm ${
                                                expanded ? 'col-span-full border-zinc-400' : 'border-zinc-200'
                                            }`}
                                        >
                                            <h3>
                                                <button
                                                    type="button"
                                                    id={`toggle-${id}`}
                                                    aria-expanded={expanded}
                                                    aria-controls={expanded ? `content-${id}` : undefined}
                                                    onClick={() => toggleSection(id)}
                                                    className={`flex w-full items-start justify-between gap-4 rounded-xl p-6 text-left text-lg font-medium transition hover:bg-zinc-50 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-zinc-600 ${
                                                        expanded ? '' : 'min-h-56'
                                                    }`}
                                                >
                                                    {title}
                                                    <span
                                                        aria-hidden="true"
                                                        className="text-2xl leading-7 text-zinc-400"
                                                    >
                                                        {expanded ? '−' : '+'}
                                                    </span>
                                                </button>
                                            </h3>

                                            {expanded && (
                                                <div
                                                    id={`content-${id}`}
                                                    role="region"
                                                    aria-labelledby={`toggle-${id}`}
                                                    className="px-6 pb-6"
                                                >
                                                    <Suspense
                                                        fallback={
                                                            <p role="status" className="text-sm text-zinc-500">
                                                                Loading section…
                                                            </p>
                                                        }
                                                    >
                                                        <SectionContent key={id} title={title} />
                                                    </Suspense>
                                                </div>
                                            )}
                                        </article>
                                    );
                                })}
                            </div>
                        </section>
                    ))}
                </div>
            </div>
        </main>
    );
}
