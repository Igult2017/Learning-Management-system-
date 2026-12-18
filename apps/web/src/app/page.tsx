import Header from '@/components/ui/Header';
import Hero from '@/components/ui/Hero';
import CourseSection from '@/components/ui/CourseSection';
import Footer from '@/components/ui/Footer';
import { defaultSiteContent } from '@/config/siteContent';

export default function HomePage() {
  const content = defaultSiteContent;

  return (
    <>
      <Header config={content.header} />
      <main>
        <Hero config={content.hero} />
        {content.courseSections.map((section) => (
          <CourseSection key={section.id} config={section} />
        ))}
      </main>
      <Footer config={content.footer} />
    </>
  );
}