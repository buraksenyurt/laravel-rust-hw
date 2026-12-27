import { Head, Link, usePage } from '@inertiajs/react';
import type { Book } from '@/types/models';
import AppLayout from '@/layouts/AppLayout';
import type { ReactNode } from 'react';

export default function Index({ books }: { books: Book[] }) {
    const { props, flash } = usePage<{ name: string }>();
    const { name } = props;

    return (
        <>
            <Head title="Kitaplar" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-3xl font-semibold">{name}</h1>
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}
                <div className="mb-6 flex items-center gap-4">
                    <Link href="/books/create" className="underline">
                        + Kitap ekle
                    </Link>
                    {import.meta.env.DEV && (
                        <Link href="/lab/scope-bindings" className="text-sm text-red-700 underline">
                            🧪 Laboratuvar
                        </Link>
                    )}
                </div>
                <ul className="flex flex-col gap-4">
                    {books.map((book) => (
                        <li key={book.id} className="rounded-lg border border-black/10 p-4">
                            <Link href={`/books/${book.id}`} className="text-lg font-medium hover:underline">
                                {book.title}
                            </Link>
                            <p className="text-sm text-gray-600">
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')} ·{' '}
                                {book.quotes_count ?? 0} alıntı
                            </p>
                            {book.notes && <p className="mt-2 text-sm">{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
