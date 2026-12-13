import { Head, Link, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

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
                <Link href="/books/create" className="mb-6 inline-block underline">
                    + Kitap ekle
                </Link>
                <ul className="flex flex-col gap-4">
                    {books.map((book) => (
                        <li key={book.id} className="rounded-lg border border-black/10 p-4">
                            <Link href={`/books/${book.id}`} className="text-lg font-medium hover:underline">
                                {book.title}
                            </Link>
                            <p className="text-sm text-gray-600">
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                            </p>
                            {book.notes && <p className="mt-2 text-sm">{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
