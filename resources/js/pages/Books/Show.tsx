import { Head, Link, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

export default function Show({ book }: { book: Book }) {
    const { flash } = usePage();

    return (
        <>
            <Head title={book.title} />
            <main className="mx-auto max-w-2xl p-8">
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}

                <Link href="/books" className="text-sm underline">
                    Tüm kitaplar
                </Link>

                <h1 className="mt-4 text-3xl font-semibold">{book.title}</h1>
                <p className="mt-1 text-gray-600">
                    {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                </p>

                {book.notes ? (
                    <p className="mt-6 whitespace-pre-line">{book.notes}</p>
                ) : (
                    <p className="mt-6 text-sm text-gray-500">Bu kitap için henüz not yok.</p>
                )}
            </main>
        </>
    );
}
