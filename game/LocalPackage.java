import com.android.apksig.ApkSigner;
import java.io.File;
import java.util.Collections;
import sun.security.tools.keytool.CertAndKeyGen;
import sun.security.x509.X500Name;
public class LocalPackage {
    // One private test build. No existing developer credentials or key files are used.
    public static void main(String[] args) throws Exception {
        if(new File(args[1]).exists())throw new IllegalArgumentException("Output already present");
        CertAndKeyGen certificate = new CertAndKeyGen("RSA","SHA256withRSA");
        certificate.generate(3072);
        var subject = new X500Name("CN=Petualangan Si Jenius, O=Belajar Bersama, C=ID");
        var pub = certificate.getSelfCertificate(subject, 25L*365*86400);
        var signer=new ApkSigner.SignerConfig.Builder("JENIUS",certificate.getPrivateKey(),Collections.singletonList(pub)).build();
        new ApkSigner.Builder(Collections.singletonList(signer))
            .setInputApk(new File(args[0])).setOutputApk(new File(args[1]))
            .setMinSdkVersion(26).setV1SigningEnabled(false).setV2SigningEnabled(true)
            .setV3SigningEnabled(true).setV4SigningEnabled(false).build().sign();
    }
}
